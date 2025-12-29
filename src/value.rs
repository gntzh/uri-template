use std::{
    borrow::{Borrow, Cow},
    collections::{BTreeMap, HashMap},
    hash::Hash,
};

pub trait Values<'a> {
    fn get(&self, key: &str) -> Option<&Value<'a>>;
    fn insert(&mut self, key: impl Into<Cow<'a, str>>, value: impl Into<Value<'a>>);
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Value<'a> {
    Scalar(Cow<'a, str>),
    List(Cow<'a, [Cow<'a, str>]>),
    /// An ordered associative array of key-value pairs
    Keys(Cow<'a, [(Cow<'a, str>, Cow<'a, str>)]>),
}

#[cfg(feature = "serde")]
pub use serde_impl::deserialize_owned_value;

#[cfg(feature = "serde")]
mod serde_impl {
    use std::{borrow::Cow, marker::PhantomData};

    use super::Value;
    use serde::{Deserialize, de::Visitor};

    pub fn deserialize_owned_value<'de, D>(deserializer: D) -> Result<Value<'static>, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer
            .deserialize_any(ValueVisitor(PhantomData))
            .map(move |v| v.into_owned())
    }

    pub struct ScalarValue<'a>(pub Cow<'a, str>);
    impl<'a> From<ScalarValue<'a>> for Value<'a> {
        fn from(val: ScalarValue<'a>) -> Self {
            Value::Scalar(val.0)
        }
    }

    pub struct ScalarValueVisitor<'a>(PhantomData<&'a ()>);
    impl<'de: 'a, 'a> Deserialize<'de> for ScalarValue<'a> {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            deserializer.deserialize_any(ScalarValueVisitor(PhantomData))
        }
    }
    impl<'de: 'a, 'a> Visitor<'de> for ScalarValueVisitor<'a> {
        type Value = ScalarValue<'a>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter
                .write_str("a string/number/boolean, list of value, or list of key-value pairs")
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Ok(ScalarValue(v.to_owned().into()))
        }

        fn visit_borrowed_str<E>(self, v: &'de str) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Ok(ScalarValue(Cow::Borrowed(v)))
        }

        fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Ok(ScalarValue(v.into()))
        }

        fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Ok(ScalarValue(v.to_string().into()))
        }

        fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Ok(ScalarValue(v.to_string().into()))
        }

        fn visit_i128<E>(self, v: i128) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Ok(ScalarValue(v.to_string().into()))
        }

        fn visit_u128<E>(self, v: u128) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Ok(ScalarValue(v.to_string().into()))
        }

        fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            Ok(ScalarValue(v.to_string().into()))
        }
    }

    pub struct ValueVisitor<'a>(PhantomData<&'a ()>);
    impl<'de: 'a, 'a> Deserialize<'de> for Value<'a> {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            deserializer.deserialize_any(ValueVisitor(PhantomData))
        }
    }

    impl<'de: 'a, 'a> Visitor<'de> for ValueVisitor<'a> {
        type Value = Value<'a>;
        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter
                .write_str("a string/number/boolean, list of value, or list of key-value pairs")
        }

        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
        where
            A: serde::de::SeqAccess<'de>,
        {
            let mut values = Vec::new();

            while let Some(value) = seq.next_element::<ScalarValue<'a>>()? {
                values.push(value.0);
            }
            Ok(Value::List(Cow::Owned(values)))
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
            A: serde::de::MapAccess<'de>,
        {
            let mut items = Vec::new();
            while let Some((key, value)) = map.next_entry::<Cow<'a, str>, ScalarValue<'a>>()? {
                items.push((key, value.0));
            }
            Ok(Value::Keys(Cow::Owned(items)))
        }

        // delegate to ScalarValueVisitor
        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            ScalarValueVisitor(PhantomData).visit_str(v).map(Into::into)
        }
        fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            ScalarValueVisitor(PhantomData)
                .visit_string(v)
                .map(Into::into)
        }
        fn visit_borrowed_str<E>(self, v: &'de str) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            ScalarValueVisitor(PhantomData)
                .visit_borrowed_str(v)
                .map(Into::into)
        }
        fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            ScalarValueVisitor(PhantomData)
                .visit_bool(v)
                .map(Into::into)
        }
        fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            ScalarValueVisitor(PhantomData).visit_i64(v).map(Into::into)
        }
        fn visit_i128<E>(self, v: i128) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            ScalarValueVisitor(PhantomData)
                .visit_i128(v)
                .map(Into::into)
        }
        fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            ScalarValueVisitor(PhantomData).visit_u64(v).map(Into::into)
        }
        fn visit_u128<E>(self, v: u128) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            ScalarValueVisitor(PhantomData)
                .visit_u128(v)
                .map(Into::into)
        }
        fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
        where
            E: serde::de::Error,
        {
            ScalarValueVisitor(PhantomData).visit_f64(v).map(Into::into)
        }
    }
}

// impl<'a> Values<'a> for BTreeMap<String, Value<'a>> {
//     fn get(&'a self, key: &str) -> Option<&'a Value<'a>> {
//         self.get(key)
//     }

//     fn insert(&'a mut self, key: impl Into<Cow<'a, str>>, value: impl Into<Value<'a>>) {
//         self.insert(key.into().into_owned(), value.into());
//     }
// }

impl<'a> Values<'a> for BTreeMap<String, Option<Value<'a>>> {
    fn get(&self, key: &str) -> Option<&Value<'a>> {
        self.get(key).and_then(Option::as_ref)
    }

    fn insert(&mut self, key: impl Into<Cow<'a, str>>, value: impl Into<Value<'a>>) {
        self.insert(key.into().into_owned(), Some(value.into()));
    }
}

// impl<'a> Values<'a> for BTreeMap<Cow<'a, str>, Value<'a>> {
//     fn get(&'a self, key: &str) -> Option<&'a Value<'a>> {
//         self.get(key)
//     }

//     fn insert(&'a mut self, key: impl Into<Cow<'a, str>>, value: impl Into<Value<'a>>) {
//         self.insert(key.into(), value.into());
//     }
// }

// impl<'a> Values<'a> for BTreeMap<Cow<'a, str>, Option<Value<'a>>> {
//     fn get(&'a self, key: &str) -> Option<&'a Value<'a>> {
//         self.get(key).and_then(|v| v.as_ref())
//     }

//     fn insert(&'a mut self, key: impl Into<Cow<'a, str>>, value: impl Into<Value<'a>>) {
//         self.insert(key.into(), Some(value.into()));
//     }
// }

impl Value<'_> {
    pub fn into_owned(self) -> Value<'static> {
        match self {
            Self::Scalar(s) => Value::Scalar(Cow::Owned(s.into_owned())),
            Self::List(list) => Value::List(Cow::Owned(
                list.into_owned()
                    .into_iter()
                    .map(|s| Cow::Owned(s.into_owned()))
                    .collect(),
            )),
            Self::Keys(items) => Value::Keys(Cow::Owned(
                items
                    .into_owned()
                    .into_iter()
                    .map(|(k, v)| (Cow::Owned(k.into_owned()), Cow::Owned(v.into_owned())))
                    .collect(),
            )),
        }
    }

    pub(crate) fn should_expand(&self) -> bool {
        match self {
            Self::Scalar(_) => true,
            Self::List(s) => !s.is_empty(),
            Self::Keys(items) => !items.is_empty(),
        }
    }
}

trait Map {
    fn get(&self, key: &str) -> Option<Cow<'_, str>>;
}

impl<K, V> Map for BTreeMap<K, V>
where
    K: Borrow<str> + Ord,
    V: AsRef<str>,
{
    fn get(&self, key: &str) -> Option<Cow<'_, str>> {
        BTreeMap::get(self, key).map(AsRef::as_ref).map(Into::into)
    }
}

impl<K, V> Map for HashMap<K, V>
where
    K: Borrow<str> + Hash + Eq,
    V: AsRef<str>,
{
    fn get(&self, key: &str) -> Option<Cow<'_, str>> {
        // [("a", "a")].into_iter().collect()
        HashMap::get(self, key).map(AsRef::as_ref).map(Into::into)
    }
}
