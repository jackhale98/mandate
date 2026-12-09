//! Internally tagged enums read without serde's buffered path (the engine's
//! download size).
//!
//! `#[serde(tag = "type")]` makes serde read the whole object into its private
//! `Content` tree first, find the tag, and then read the variant again from
//! that tree: every type under the enum is compiled a second time for the
//! tree (about 2 MB of the engine in December 2026). [`internally_tagged!`]
//! reads the same JSON in one pass instead. The enum derives serde's
//! externally tagged code under `#[serde(remote = "Self")]` (inherent
//! `serialize` and `deserialize` functions), and the macro writes the
//! `Serialize` and `Deserialize` impls around them:
//!
//! - **Writing**: [`TagSerializer`] turns the derived
//!   `serialize_struct_variant`, `serialize_unit_variant` and
//!   `serialize_newtype_variant` calls into the calls serde's internally
//!   tagged code makes (a struct named after the enum, the tag first, then
//!   the fields), so every serializer sees the same calls and JSON the same
//!   bytes.
//! - **Reading**: when the tag is the object's first key (always, for what
//!   the engine writes), its value names the variant and the variant's
//!   fields are read straight from the rest of the object. When it is not
//!   (hand-written content may put it anywhere), the object is read as JSON
//!   values, written again with the tag first and read from that text: one
//!   compiled reader for both. A missing or repeated tag, unknown variants,
//!   aliases, `deny_unknown_fields` and defaults are accepted or refused as
//!   serde's own code does. One difference: serde also reads a sequence
//!   whose first element is the tag (`["all", [...]]`); nothing writes that
//!   form, and here it is refused ("expected internally tagged enum …"), as
//!   a reader for it would be another copy of every variant.
//!
//! Use: on the enum, `#[derive(Serialize, Deserialize)]`,
//! `#[serde(remote = "Self")]` in an attribute of its own, the other serde
//! attributes without `tag`, and `#[schemars(tag = "type", !remote)]` or
//! `#[ts(tag = "type")]` where the enum derives a schema or TypeScript type;
//! then `mandate_core::internally_tagged!(Enum, "type");`.

use serde::de::{
    self, DeserializeOwned, DeserializeSeed, EnumAccess, IgnoredAny, MapAccess, VariantAccess,
    Visitor,
};
use serde::ser::{self, Impossible, SerializeMap, SerializeStruct};
use serde::{Deserializer, Serialize, Serializer, forward_to_deserialize_any};
use std::fmt;
use std::marker::PhantomData;

#[doc(hidden)]
pub use serde as __serde;

/// Writes `Serialize` and `Deserialize` for an internally tagged enum that
/// derives serde's externally tagged code under `#[serde(remote = "Self")]`
/// (module docs). `ser` or `de` alone writes one of the two.
#[macro_export]
macro_rules! internally_tagged {
    ($ty:ident, $tag:literal) => {
        $crate::internally_tagged!(ser $ty, $tag);
        $crate::internally_tagged!(de $ty, $tag);
    };
    (ser $ty:ident, $tag:literal) => {
        impl $crate::tagged::__serde::Serialize for $ty {
            fn serialize<S>(&self, serializer: S) -> ::core::result::Result<S::Ok, S::Error>
            where
                S: $crate::tagged::__serde::Serializer,
            {
                // The inherent function: the derived, externally tagged code.
                $ty::serialize(self, $crate::tagged::TagSerializer::new(serializer, $tag))
            }
        }
    };
    (de $ty:ident, $tag:literal) => {
        impl<'de> $crate::tagged::TaggedEnum<'de> for $ty {
            const NAME: &'static str = stringify!($ty);
            const TAG: &'static str = $tag;
            fn read_variant<D>(deserializer: D) -> ::core::result::Result<Self, D::Error>
            where
                D: $crate::tagged::__serde::Deserializer<'de>,
            {
                // The inherent function: the derived, externally tagged code.
                $ty::deserialize(deserializer)
            }
        }
        impl<'de> $crate::tagged::__serde::Deserialize<'de> for $ty {
            fn deserialize<D>(deserializer: D) -> ::core::result::Result<Self, D::Error>
            where
                D: $crate::tagged::__serde::Deserializer<'de>,
            {
                $crate::tagged::deserialize(deserializer)
            }
        }
    };
}

/// An enum read by [`deserialize`]: its derived, externally tagged reader
/// and its tag. Written by [`internally_tagged!`].
pub trait TaggedEnum<'de>: Sized {
    /// The enum's name, for "expected internally tagged enum …".
    const NAME: &'static str;
    /// The tag's key.
    const TAG: &'static str;
    /// The derived reader: asks for an enum and reads the variant.
    fn read_variant<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error>;
}

/// Reads an internally tagged enum (module docs).
pub fn deserialize<'de, T, D>(deserializer: D) -> Result<T, D::Error>
where
    T: TaggedEnum<'de> + DeserializeOwned,
    D: Deserializer<'de>,
{
    deserializer.deserialize_map(TaggedVisitor::<T>(PhantomData))
}

struct TaggedVisitor<T>(PhantomData<T>);

impl<'de, T> Visitor<'de> for TaggedVisitor<T>
where
    T: TaggedEnum<'de> + DeserializeOwned,
{
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "internally tagged enum {}", T::NAME)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<T, A::Error> {
        let mut before: Vec<(String, serde_json::Value)> = Vec::new();
        loop {
            match map.next_key_seed(KeySeed)? {
                None => return Err(de::Error::missing_field(T::TAG)),
                Some(k) if k.as_str() == T::TAG => break,
                Some(k) => {
                    let v = map.next_value::<serde_json::Value>()?;
                    before.push((k.into_owned(), v));
                }
            }
        }
        if before.is_empty() {
            return T::read_variant(Rest(Checked { map, tag: T::TAG }));
        }
        // The tag is not first: write the object again with the tag first and
        // read that (one compiled reader, module docs).
        let tag = map.next_value::<serde_json::Value>()?;
        let mut rest = Checked { map, tag: T::TAG };
        let mut entries = before;
        while let Some(k) = rest.next_key_seed(KeySeed)? {
            entries.push((k.into_owned(), rest.map.next_value::<serde_json::Value>()?));
        }
        let text = tag_first(T::TAG, &tag, &entries).map_err(de::Error::custom)?;
        serde_json::from_str::<T>(&text).map_err(|e| de::Error::custom(without_position(&e)))
    }
}

/// The object as JSON text, the tag first, the other entries in their order.
fn tag_first(
    tag: &str,
    value: &serde_json::Value,
    entries: &[(String, serde_json::Value)],
) -> serde_json::Result<String> {
    let mut text = String::from("{");
    text.push_str(&serde_json::to_string(tag)?);
    text.push(':');
    text.push_str(&serde_json::to_string(value)?);
    for (k, v) in entries {
        text.push(',');
        text.push_str(&serde_json::to_string(k)?);
        text.push(':');
        text.push_str(&serde_json::to_string(v)?);
    }
    text.push('}');
    Ok(text)
}

/// An error from reading the rewritten text, without that text's position
/// (the outer reader adds the position in the real input).
fn without_position(e: &serde_json::Error) -> String {
    let s = e.to_string();
    match s.rfind(" at line ") {
        Some(i) if e.line() != 0 => s[..i].to_string(),
        _ => s,
    }
}

/// A map key, borrowed from the input when it can be.
enum Key<'de> {
    Borrowed(&'de str),
    Owned(String),
}

impl Key<'_> {
    fn as_str(&self) -> &str {
        match self {
            Key::Borrowed(s) => s,
            Key::Owned(s) => s,
        }
    }

    fn into_owned(self) -> String {
        match self {
            Key::Borrowed(s) => s.to_string(),
            Key::Owned(s) => s,
        }
    }
}

struct KeySeed;

impl<'de> DeserializeSeed<'de> for KeySeed {
    type Value = Key<'de>;

    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Key<'de>, D::Error> {
        d.deserialize_str(self)
    }
}

impl<'de> Visitor<'de> for KeySeed {
    type Value = Key<'de>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a string key")
    }

    fn visit_borrowed_str<E: de::Error>(self, v: &'de str) -> Result<Key<'de>, E> {
        Ok(Key::Borrowed(v))
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Key<'de>, E> {
        Ok(Key::Owned(v.to_string()))
    }

    fn visit_string<E: de::Error>(self, v: String) -> Result<Key<'de>, E> {
        Ok(Key::Owned(v))
    }
}

/// A key handed to a field visitor.
struct KeyDe<'de, E>(Key<'de>, PhantomData<E>);

impl<'de, E: de::Error> Deserializer<'de> for KeyDe<'de, E> {
    type Error = E;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, E> {
        match self.0 {
            Key::Borrowed(s) => visitor.visit_borrowed_str(s),
            Key::Owned(s) => visitor.visit_string(s),
        }
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

/// The entries after the tag: a repeated tag is refused, as serde's own
/// code refuses it.
struct Checked<A> {
    map: A,
    tag: &'static str,
}

impl<'de, A: MapAccess<'de>> MapAccess<'de> for Checked<A> {
    type Error = A::Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, A::Error> {
        match self.map.next_key_seed(KeySeed)? {
            None => Ok(None),
            Some(k) if k.as_str() == self.tag => Err(de::Error::duplicate_field(self.tag)),
            Some(k) => seed.deserialize(KeyDe(k, PhantomData)).map(Some),
        }
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, A::Error> {
        self.map.next_value_seed(seed)
    }

    fn size_hint(&self) -> Option<usize> {
        self.map.size_hint()
    }
}

/// The object after its tag, offered to the derived reader as an enum whose
/// variant is the tag's value.
struct Rest<A>(Checked<A>);

impl<'de, A: MapAccess<'de>> Deserializer<'de> for Rest<A> {
    type Error = A::Error;

    fn deserialize_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, A::Error> {
        Err(de::Error::custom(
            "an internally tagged enum is read as an enum",
        ))
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, A::Error> {
        visitor.visit_enum(self)
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct identifier ignored_any
    }
}

impl<'de, A: MapAccess<'de>> EnumAccess<'de> for Rest<A> {
    type Error = A::Error;
    type Variant = Self;

    fn variant_seed<V: DeserializeSeed<'de>>(
        mut self,
        seed: V,
    ) -> Result<(V::Value, Self), A::Error> {
        let v = self.0.map.next_value_seed(seed)?;
        Ok((v, self))
    }
}

impl<'de, A: MapAccess<'de>> VariantAccess<'de> for Rest<A> {
    type Error = A::Error;

    /// The other entries are read and ignored, as serde's own code does.
    fn unit_variant(mut self) -> Result<(), A::Error> {
        while self.0.next_key_seed(PhantomData::<IgnoredAny>)?.is_some() {
            self.0.next_value::<IgnoredAny>()?;
        }
        Ok(())
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, A::Error> {
        seed.deserialize(de::value::MapAccessDeserializer::new(self.0))
    }

    fn tuple_variant<V: Visitor<'de>>(
        self,
        _len: usize,
        _visitor: V,
    ) -> Result<V::Value, A::Error> {
        Err(de::Error::custom(
            "an internally tagged enum has no tuple variants",
        ))
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, A::Error> {
        visitor.visit_map(self.0)
    }
}

/// Turns the derived, externally tagged writer's calls into serde's
/// internally tagged ones (module docs).
pub struct TagSerializer<S> {
    inner: S,
    tag: &'static str,
}

impl<S> TagSerializer<S> {
    pub fn new(inner: S, tag: &'static str) -> Self {
        TagSerializer { inner, tag }
    }
}

fn unexpected<E: ser::Error>() -> E {
    E::custom("an internally tagged enum writes struct, unit and newtype variants only")
}

/// The fields of a struct variant, written into the struct after the tag.
pub struct TaggedFields<T>(T);

impl<T: SerializeStruct> ser::SerializeStructVariant for TaggedFields<T> {
    type Ok = T::Ok;
    type Error = T::Error;

    fn serialize_field<V: ?Sized + Serialize>(
        &mut self,
        key: &'static str,
        value: &V,
    ) -> Result<(), T::Error> {
        self.0.serialize_field(key, value)
    }

    fn skip_field(&mut self, key: &'static str) -> Result<(), T::Error> {
        self.0.skip_field(key)
    }

    fn end(self) -> Result<T::Ok, T::Error> {
        self.0.end()
    }
}

macro_rules! refuse {
    ($($f:ident($($a:ty),*);)*) => {
        $(fn $f(self, $(_: $a),*) -> Result<Self::Ok, Self::Error> { Err(unexpected()) })*
    };
}

impl<S: Serializer> Serializer for TagSerializer<S> {
    type Ok = S::Ok;
    type Error = S::Error;
    type SerializeSeq = Impossible<S::Ok, S::Error>;
    type SerializeTuple = Impossible<S::Ok, S::Error>;
    type SerializeTupleStruct = Impossible<S::Ok, S::Error>;
    type SerializeTupleVariant = Impossible<S::Ok, S::Error>;
    type SerializeMap = Impossible<S::Ok, S::Error>;
    type SerializeStruct = Impossible<S::Ok, S::Error>;
    type SerializeStructVariant = TaggedFields<S::SerializeStruct>;

    fn serialize_unit_variant(
        self,
        name: &'static str,
        _index: u32,
        variant: &'static str,
    ) -> Result<S::Ok, S::Error> {
        let mut st = self.inner.serialize_struct(name, 1)?;
        st.serialize_field(self.tag, variant)?;
        st.end()
    }

    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _name: &'static str,
        _index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<S::Ok, S::Error> {
        value.serialize(NewtypeTag {
            inner: self.inner,
            tag: self.tag,
            variant,
        })
    }

    fn serialize_struct_variant(
        self,
        name: &'static str,
        _index: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, S::Error> {
        let mut st = self.inner.serialize_struct(name, len + 1)?;
        st.serialize_field(self.tag, variant)?;
        Ok(TaggedFields(st))
    }

    refuse! {
        serialize_bool(bool); serialize_i8(i8); serialize_i16(i16); serialize_i32(i32);
        serialize_i64(i64); serialize_u8(u8); serialize_u16(u16); serialize_u32(u32);
        serialize_u64(u64); serialize_f32(f32); serialize_f64(f64); serialize_char(char);
        serialize_str(&str); serialize_bytes(&[u8]); serialize_none(); serialize_unit();
        serialize_unit_struct(&'static str);
    }

    fn serialize_some<T: ?Sized + Serialize>(self, _: &T) -> Result<S::Ok, S::Error> {
        Err(unexpected())
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        _: &T,
    ) -> Result<S::Ok, S::Error> {
        Err(unexpected())
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq, S::Error> {
        Err(unexpected())
    }
    fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple, S::Error> {
        Err(unexpected())
    }
    fn serialize_tuple_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleStruct, S::Error> {
        Err(unexpected())
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleVariant, S::Error> {
        Err(unexpected())
    }
    fn serialize_map(self, _: Option<usize>) -> Result<Self::SerializeMap, S::Error> {
        Err(unexpected())
    }
    fn serialize_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeStruct, S::Error> {
        Err(unexpected())
    }
}

/// A newtype variant's value, written with the tag first (serde's
/// `TaggedSerializer`, for the struct and map values the engine's enums hold).
struct NewtypeTag<S> {
    inner: S,
    tag: &'static str,
    variant: &'static str,
}

impl<S: Serializer> Serializer for NewtypeTag<S> {
    type Ok = S::Ok;
    type Error = S::Error;
    type SerializeSeq = Impossible<S::Ok, S::Error>;
    type SerializeTuple = Impossible<S::Ok, S::Error>;
    type SerializeTupleStruct = Impossible<S::Ok, S::Error>;
    type SerializeTupleVariant = Impossible<S::Ok, S::Error>;
    type SerializeMap = S::SerializeMap;
    type SerializeStruct = S::SerializeStruct;
    type SerializeStructVariant = Impossible<S::Ok, S::Error>;

    fn serialize_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<S::SerializeStruct, S::Error> {
        let mut st = self.inner.serialize_struct(name, len + 1)?;
        st.serialize_field(self.tag, self.variant)?;
        Ok(st)
    }

    fn serialize_map(self, len: Option<usize>) -> Result<S::SerializeMap, S::Error> {
        let mut map = self.inner.serialize_map(len.map(|l| l + 1))?;
        map.serialize_entry(self.tag, self.variant)?;
        Ok(map)
    }

    fn serialize_newtype_struct<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<S::Ok, S::Error> {
        value.serialize(self)
    }

    refuse! {
        serialize_bool(bool); serialize_i8(i8); serialize_i16(i16); serialize_i32(i32);
        serialize_i64(i64); serialize_u8(u8); serialize_u16(u16); serialize_u32(u32);
        serialize_u64(u64); serialize_f32(f32); serialize_f64(f64); serialize_char(char);
        serialize_str(&str); serialize_bytes(&[u8]); serialize_none(); serialize_unit();
        serialize_unit_struct(&'static str); serialize_unit_variant(&'static str, u32, &'static str);
    }

    fn serialize_some<T: ?Sized + Serialize>(self, _: &T) -> Result<S::Ok, S::Error> {
        Err(unexpected())
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: &T,
    ) -> Result<S::Ok, S::Error> {
        Err(unexpected())
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Self::SerializeSeq, S::Error> {
        Err(unexpected())
    }
    fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple, S::Error> {
        Err(unexpected())
    }
    fn serialize_tuple_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleStruct, S::Error> {
        Err(unexpected())
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeTupleVariant, S::Error> {
        Err(unexpected())
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<Self::SerializeStructVariant, S::Error> {
        Err(unexpected())
    }
}

#[cfg(test)]
mod tests {
    //! The same enums twice: as serde derives them (`tag = "type"`) and as
    //! [`internally_tagged!`] reads and writes them. Every input must give the
    //! same value or an error in both, and every value the same JSON.
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct Inner {
        a: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        b: Option<String>,
    }

    mod serde_way {
        use super::Inner;
        use serde::{Deserialize, Serialize};
        use std::collections::BTreeMap;

        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        pub enum E {
            Unit,
            Struct {
                x: i64,
                #[serde(default, skip_serializing_if = "Option::is_none")]
                y: Option<f64>,
                #[serde(default, alias = "zz")]
                z: Vec<E>,
            },
            #[serde(alias = "old")]
            Renamed {
                s: String,
            },
            Newtype(Inner),
            Map(BTreeMap<String, u32>),
            Deep(Strict),
        }

        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
        pub enum Strict {
            U,
            S {
                x: u8,
                #[serde(default)]
                e: Option<Box<E>>,
            },
        }
    }

    mod ours {
        use super::Inner;
        use serde::{Deserialize, Serialize};
        use std::collections::BTreeMap;

        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(remote = "Self")]
        #[serde(rename_all = "snake_case")]
        pub enum E {
            Unit,
            Struct {
                x: i64,
                #[serde(default, skip_serializing_if = "Option::is_none")]
                y: Option<f64>,
                #[serde(default, alias = "zz")]
                z: Vec<E>,
            },
            #[serde(alias = "old")]
            Renamed {
                s: String,
            },
            Newtype(Inner),
            Map(BTreeMap<String, u32>),
            Deep(Strict),
        }
        crate::internally_tagged!(E, "type");

        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(remote = "Self")]
        #[serde(rename_all = "snake_case", deny_unknown_fields)]
        pub enum Strict {
            U,
            S {
                x: u8,
                #[serde(default)]
                e: Option<Box<E>>,
            },
        }
        crate::internally_tagged!(Strict, "kind");
    }

    /// An error's message without its position.
    fn message(e: &serde_json::Error) -> String {
        let s = e.to_string();
        match s.rfind(" at line ") {
            Some(i) => s[..i].to_string(),
            None => s,
        }
    }

    fn both(input: &str) -> (Result<String, String>, Result<String, String>) {
        let a = serde_json::from_str::<serde_way::E>(input)
            .map(|v| serde_json::to_string(&v).unwrap())
            .map_err(|e| message(&e));
        let b = serde_json::from_str::<ours::E>(input)
            .map(|v| serde_json::to_string(&v).unwrap())
            .map_err(|e| message(&e));
        (a, b)
    }

    const SAME: &[&str] = &[
        r#"{"type":"unit"}"#,
        r#"{"type":"unit","extra":1}"#,
        r#"{"extra":[1,{"a":2}],"type":"unit"}"#,
        r#"{"type":"struct","x":1}"#,
        r#"{"type":"struct","x":1,"y":2.5,"z":[{"type":"unit"},{"x":3,"type":"struct","zz":[]}]}"#,
        r#"{"x":-7,"type":"struct","y":null}"#,
        r#"{"x":1,"y":0.1,"type":"struct"}"#,
        r#"{"x":-9223372036854775808,"y":1e300,"type":"struct"}"#,
        r#"{"x":3,"y":-0.0,"type":"struct","z":[{"y":5e-324,"type":"struct","x":0}]}"#,
        r#"{"type":"renamed","s":"a\"bé\\n"}"#,
        r#"{"type":"old","s":"x"}"#,
        r#"{"type":"newtype","a":5}"#,
        r#"{"a":5,"type":"newtype","b":"q"}"#,
        r#"{"type":"newtype","a":5,"c":1}"#,
        r#"{"type":"map","k":1,"j":2}"#,
        r#"{"k":1,"type":"map","j":2}"#,
        r#"{"type":"deep","kind":"u"}"#,
        r#"{"kind":"s","type":"deep","x":4,"e":{"type":"unit"}}"#,
        r#"{"type":"deep","kind":"u","x":9}"#,
        r#"{"type":"unit"}"#,
        r#"{"type":0}"#,
        r#"{"type":"struct","x":"str"}"#,
        r#"{"type":"struct"}"#,
        r#"{"type":"nope"}"#,
        r#"{"x":1}"#,
        r#"{}"#,
        r#"{"type":"struct","type":"unit"}"#,
        r#"{"type":"unit","type":"unit"}"#,
        r#"{"x":1,"type":"struct","type":"struct"}"#,
        r#"{"type":"deep","kind":"s","x":1,"bad":2}"#,
        r#"{"type":"deep","x":1,"kind":"s","bad":2}"#,
        r#"{"type":"struct","x":1,"x":2}"#,
        r#"{"type":5.5}"#,
        r#"5"#,
        r#"null"#,
        r#""unit""#,
    ];

    #[test]
    fn reads_and_writes_as_serde_does() {
        for input in SAME {
            let (a, b) = both(input);
            assert_eq!(a.is_ok(), b.is_ok(), "{input}: {a:?} against {b:?}");
            if a.is_ok() {
                assert_eq!(a, b, "{input}");
            }
        }
    }

    #[test]
    fn values_and_errors_are_the_same() {
        for input in SAME {
            let a = serde_json::from_str::<serde_way::E>(input);
            let b = serde_json::from_str::<ours::E>(input);
            match (a, b) {
                (Ok(a), Ok(b)) => {
                    // Same value: the JSON in every form, and the floats to the bit.
                    assert_eq!(
                        serde_json::to_string(&a).unwrap(),
                        serde_json::to_string(&b).unwrap()
                    );
                    assert_eq!(
                        serde_json::to_string_pretty(&a).unwrap(),
                        serde_json::to_string_pretty(&b).unwrap()
                    );
                    assert_eq!(
                        serde_json::to_value(&a).unwrap(),
                        serde_json::to_value(&b).unwrap()
                    );
                    assert_eq!(format!("{a:?}"), format!("{b:?}"), "{input}");
                }
                (Err(a), Err(b)) => {
                    let (a, b) = (message(&a), message(&b));
                    // serde reads a missing field's error from its buffer with
                    // the enum's wording; the rest are the same words.
                    if !(a.starts_with("missing field") || a.starts_with("invalid type")) {
                        assert_eq!(a, b, "{input}");
                    }
                }
                (a, b) => panic!("{input}: {a:?} against {b:?}"),
            }
        }
    }

    #[test]
    fn writes_every_variant_as_serde_does() {
        let json = [
            r#"{"type":"unit"}"#,
            r#"{"type":"struct","x":1,"z":[]}"#,
            r#"{"type":"struct","x":1,"y":0.30000000000000004,"z":[{"type":"renamed","s":"é"}]}"#,
            r#"{"type":"newtype","a":2}"#,
            r#"{"type":"newtype","a":2,"b":"x"}"#,
            r#"{"type":"map","k":3}"#,
            r#"{"type":"deep","kind":"s","x":1,"e":{"type":"map"}}"#,
        ];
        for j in json {
            let a: serde_way::E = serde_json::from_str(j).unwrap();
            let b: ours::E = serde_json::from_str(j).unwrap();
            assert_eq!(serde_json::to_string(&a).unwrap(), j);
            assert_eq!(serde_json::to_string(&b).unwrap(), j);
        }
    }

    #[test]
    fn the_sequence_form_is_refused() {
        // serde reads `["struct", 1, null, []]`; nothing writes it (module docs).
        let input = r#"["struct",1,null,[]]"#;
        assert!(serde_json::from_str::<serde_way::E>(input).is_ok());
        let e = serde_json::from_str::<ours::E>(input).unwrap_err();
        assert!(
            e.to_string().contains("expected internally tagged enum E"),
            "{e}"
        );
    }
}
