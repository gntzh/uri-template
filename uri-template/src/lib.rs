#![cfg_attr(not(feature = "std"), no_std)]

pub use uri_template_core::{UriTemplate, Value, Values};

#[cfg(feature = "macros")]
#[doc(hidden)]
pub use uri_template_core::__private;

/// ```rust
/// use uri_template::uri_template;
/// let template = uri_template!("/hello/{name}");
/// ```
#[cfg(feature = "macros")]
pub use uri_template_macros::uri_template;
