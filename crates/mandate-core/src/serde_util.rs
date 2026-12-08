//! Serde helpers for state shapes that JSON cannot express directly.

/// Serialize a `BTreeMap` with non-string keys (e.g. tuples) as a list of
/// `[key, value]` pairs. JSON object keys must be strings, and saves and the
/// state hash are JSON (DEC-044), so tuple-keyed maps need this.
pub mod map_as_pairs {
    use serde::de::{SeqAccess, Visitor};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::collections::BTreeMap;
    use std::fmt;
    use std::marker::PhantomData;

    pub fn serialize<K, V, S>(map: &BTreeMap<K, V>, s: S) -> Result<S::Ok, S::Error>
    where
        K: Serialize,
        V: Serialize,
        S: Serializer,
    {
        s.collect_seq(map.iter())
    }

    /// Inserts the pairs as they are read, the last of equal keys winning, as
    /// `collect` would: no list in between and no sort compiled per map type
    /// (the engine's download size).
    pub fn deserialize<'de, K, V, D>(d: D) -> Result<BTreeMap<K, V>, D::Error>
    where
        K: Deserialize<'de> + Ord,
        V: Deserialize<'de>,
        D: Deserializer<'de>,
    {
        d.deserialize_seq(Pairs(PhantomData))
    }

    struct Pairs<K, V>(PhantomData<(K, V)>);

    impl<'de, K, V> Visitor<'de> for Pairs<K, V>
    where
        K: Deserialize<'de> + Ord,
        V: Deserialize<'de>,
    {
        type Value = BTreeMap<K, V>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a sequence")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut map = BTreeMap::new();
            while let Some((k, v)) = seq.next_element::<(K, V)>()? {
                map.insert(k, v);
            }
            Ok(map)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
    struct T {
        #[serde(with = "super::map_as_pairs")]
        m: BTreeMap<(u32, u32), f32>,
    }

    #[test]
    fn tuple_keys_round_trip_through_json() {
        let t = T {
            m: [((1, 2), 0.5), ((0, 9), -1.25)].into_iter().collect(),
        };
        let json = serde_json::to_string(&t).unwrap();
        assert_eq!(json, r#"{"m":[[[0,9],-1.25],[[1,2],0.5]]}"#);
        assert_eq!(serde_json::from_str::<T>(&json).unwrap(), t);
    }
}
