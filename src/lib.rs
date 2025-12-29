pub use template::{ParseError, UriTemplate};
pub use value::{Value, Values};

mod template;
pub(crate) mod utils;
mod value;

#[cfg(feature = "serde")]
pub use value::deserialize_owned_value;
