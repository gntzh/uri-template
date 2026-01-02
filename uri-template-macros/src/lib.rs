#![forbid(unsafe_code)]
use std::ops::Range;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse_quote;

use uri_template_core::{
    __private::{Literal, Modifier, Operator, Piece, Variable, deconstruct_fields},
    UriTemplate,
};

#[proc_macro]
pub fn uri_template(tokens: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let lit = syn::parse_macro_input!(tokens as syn::LitStr);
    let template = match UriTemplate::new(lit.value()) {
        Ok(t) => t,
        Err(err) => {
            return syn::Error::new(lit.span(), err.to_string())
                .to_compile_error()
                .into();
        }
    };
    let crate_path = get_crate_path();
    let (raw, pieces) = deconstruct_fields(template);
    let raw: syn::LitStr = parse_quote! { #raw };
    let pieces = pieces
        .iter()
        .map(|piece| match piece {
            Piece::Literal(literal) => {
                let literal = expand_literal(&crate_path, literal);
                quote! {
                    #crate_path::__private::Piece::Literal(#literal)
                }
            }
            Piece::Expression {
                operator,
                variables,
            } => expand_expression(&crate_path, operator, variables),
        })
        .collect::<Vec<_>>();

    let tokens = quote! {
        #crate_path::__private::from_static(#raw, &[#(#pieces),*])
    };
    tokens.into()
}

pub(crate) fn get_crate_path() -> syn::Path {
    match proc_macro_crate::crate_name("uri-template")
        .expect("uri-template is present in `Cargo.toml`")
    {
        proc_macro_crate::FoundCrate::Itself => parse_quote!(::uri_template),
        proc_macro_crate::FoundCrate::Name(name) => {
            let crate_name = format_ident!("{}", name);
            parse_quote!( ::#crate_name )
        }
    }
}

pub(crate) fn expand_literal(crate_path: &syn::Path, literal: &Literal) -> TokenStream {
    let literal_path = quote! {
        #crate_path::__private::Literal
    };
    let cow_borrowed_path = quote! {
        #crate_path::__private::Cow::Borrowed
    };
    match literal {
        Literal::Fine(Range { start, end }) => {
            quote! {
                #literal_path::Fine( #start..#end )
            }
        }
        Literal::Encoded {
            range: Range { start, end },
            decoded,
        } => {
            let decoded = match decoded {
                Ok(str) => {
                    quote! { ::core::result::Result::Ok(#cow_borrowed_path(#str)) }
                }
                Err(bytes) => {
                    quote! { ::core::result::Result::Err(#cow_borrowed_path(&[#(#bytes),*])) }
                }
            };
            quote! {
                #literal_path::Encoded {
                    range: #start..#end,
                    decoded: #decoded,
                }
            }
        }
        Literal::NeedEncode {
            range: Range { start, end },
            encoded,
        } => {
            quote! {
                #literal_path::NeedEncode {
                    range: #start..#end,
                    encoded: #cow_borrowed_path(#encoded),
                }
            }
        }
    }
}

pub(crate) fn expand_expression(
    crate_path: &syn::Path,
    operator: &Option<Operator>,
    variables: &[Variable],
) -> TokenStream {
    // Piece::Expression { operator: (), variables: () }
    let operator = match operator {
        None => quote! { ::core::option::Option::None },
        Some(operator) => {
            let operator = expand_operator(crate_path, operator);
            quote! { ::core::option::Option::Some(#operator) }
        }
    };
    let variables = variables
        .iter()
        .map(|variable| expand_variable(crate_path, variable));
    quote! {
        #crate_path::__private::Piece::Expression {
            operator: #operator,
            variables: #crate_path::__private::Cow::Borrowed(&[#(#variables),*])
        }
    }
}

pub(crate) fn expand_variable(
    crate_path: &syn::Path,
    Variable {
        range: Range { start, end },
        modifier,
    }: &Variable,
) -> TokenStream {
    let modifier = match modifier {
        None => quote! { ::core::option::Option::None },
        Some(modifier) => {
            let modifier = expand_modifier(crate_path, modifier);
            quote! { ::core::option::Option::Some(#modifier) }
        }
    };
    parse_quote! {
        #crate_path::__private::Variable {
            range: #start..#end,
            modifier: #modifier,
        }
    }
}

pub(crate) fn expand_operator(crate_path: &syn::Path, operator: &Operator) -> TokenStream {
    let operator_path = quote! { #crate_path::__private::Operator };
    match operator {
        Operator::Plus => quote! { #operator_path::Plus },
        Operator::Slash => quote! { #operator_path::Slash },
        Operator::Dot => quote! { #operator_path::Dot },
        Operator::Semi => quote! { #operator_path::Semi },
        Operator::Question => quote! { #operator_path::Question },
        Operator::Ampersand => quote! { #operator_path::Ampersand },
        Operator::Hash => quote! { #operator_path::Hash },
        Operator::Reserved(ch) => quote! { #operator_path::Reserved(#ch) },
    }
}

pub(crate) fn expand_modifier(crate_path: &syn::Path, modifier: &Modifier) -> TokenStream {
    match modifier {
        Modifier::Prefix(prefix) => {
            quote! { #crate_path::__private::Modifier::Prefix(#prefix) }
        }
        Modifier::Explode => {
            quote! { #crate_path::__private::Modifier::Explode }
        }
    }
}
