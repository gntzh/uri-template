pub use template::{ParseError, UriTemplate};
pub use value::{Value, Values};

#[cfg(feature = "serde")]
pub use value::deserialize_owned_value;

mod template;
mod value;

pub(crate) mod utils;

#[cfg(test)]
mod tests;
