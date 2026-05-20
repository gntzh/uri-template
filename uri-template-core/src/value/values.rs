use super::{Value, Values};
use alloc::borrow::Cow;

mod btree_map_impl;
pub use btree_map_impl::BTreeValues;

#[cfg(feature = "std")]
mod hash_map_impl;
#[cfg(feature = "std")]
pub use hash_map_impl::HashValues;

impl<'v, 's> Values<'v, 's> for () {
    #[inline]
    fn var(&self, _name: &str) -> Option<Cow<'_, Value<'v, 's>>> {
        None
    }
}
