pub use uri_template_core::{UriTemplate, Value, Values};

#[cfg(feature = "macros")]
pub use uri_template_macros::uri_template;

#[cfg(feature = "macros")]
#[doc(hidden)]
pub use uri_template_core::__private;
