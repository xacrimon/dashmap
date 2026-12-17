use crate::{mapref, setref, DashMap, DashSet};
use core::fmt;
use core::hash::{BuildHasher, Hash};
use core::marker::PhantomData;
use serde::de::{Deserialize, MapAccess, SeqAccess, Visitor};
use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};
use serde::Deserializer;

/// Caps a size hint to at most 1 MiB of preallocation, like serde's own
/// collection impls, since the hint can come from untrusted input
/// (e.g. a length prefix) and must not drive an unbounded allocation
/// before any entry is read.
fn cautious_size_hint<T>(hint: Option<usize>) -> usize {
    const MAX_PREALLOC_BYTES: usize = 1024 * 1024;

    match core::mem::size_of::<T>() {
        0 => 0,
        size => hint.unwrap_or(0).min(MAX_PREALLOC_BYTES / size),
    }
}

pub struct DashMapVisitor<K, V, S> {
    marker: PhantomData<fn() -> DashMap<K, V, S>>,
}

impl<K, V, S> DashMapVisitor<K, V, S>
where
    K: Eq + Hash,
    S: BuildHasher + Clone,
{
    fn new() -> Self {
        DashMapVisitor {
            marker: PhantomData,
        }
    }
}

impl<'de, K, V, S> Visitor<'de> for DashMapVisitor<K, V, S>
where
    K: Deserialize<'de> + Eq + Hash,
    V: Deserialize<'de>,
    S: BuildHasher + Clone + Default,
{
    type Value = DashMap<K, V, S>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a DashMap")
    }

    fn visit_map<M>(self, mut access: M) -> Result<Self::Value, M::Error>
    where
        M: MapAccess<'de>,
    {
        let map = DashMap::with_capacity_and_hasher(
            cautious_size_hint::<(K, V)>(access.size_hint()),
            Default::default(),
        );

        while let Some((key, value)) = access.next_entry()? {
            map.insert(key, value);
        }

        Ok(map)
    }
}

impl<'de, K, V, S> Deserialize<'de> for DashMap<K, V, S>
where
    K: Deserialize<'de> + Eq + Hash,
    V: Deserialize<'de>,
    S: BuildHasher + Clone + Default,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(DashMapVisitor::<K, V, S>::new())
    }
}

impl<K, V, H> Serialize for DashMap<K, V, H>
where
    K: Serialize + Eq + Hash,
    V: Serialize,
    H: BuildHasher + Clone,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(Some(self.len()))?;

        for ref_multi in self.iter() {
            map.serialize_entry(ref_multi.key(), ref_multi.value())?;
        }

        map.end()
    }
}

pub struct DashSetVisitor<K, S> {
    marker: PhantomData<fn() -> DashSet<K, S>>,
}

impl<K, S> DashSetVisitor<K, S>
where
    K: Eq + Hash,
    S: BuildHasher + Clone,
{
    fn new() -> Self {
        DashSetVisitor {
            marker: PhantomData,
        }
    }
}

impl<'de, K, S> Visitor<'de> for DashSetVisitor<K, S>
where
    K: Deserialize<'de> + Eq + Hash,
    S: BuildHasher + Clone + Default,
{
    type Value = DashSet<K, S>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a DashSet")
    }

    fn visit_seq<M>(self, mut access: M) -> Result<Self::Value, M::Error>
    where
        M: SeqAccess<'de>,
    {
        let map = DashSet::with_capacity_and_hasher(
            cautious_size_hint::<K>(access.size_hint()),
            Default::default(),
        );

        while let Some(key) = access.next_element()? {
            map.insert(key);
        }

        Ok(map)
    }
}

impl<'de, K, S> Deserialize<'de> for DashSet<K, S>
where
    K: Deserialize<'de> + Eq + Hash,
    S: BuildHasher + Clone + Default,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_seq(DashSetVisitor::<K, S>::new())
    }
}

impl<K, H> Serialize for DashSet<K, H>
where
    K: Serialize + Eq + Hash,
    H: BuildHasher + Clone,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(self.len()))?;

        for ref_multi in self.iter() {
            seq.serialize_element(ref_multi.key())?;
        }

        seq.end()
    }
}

macro_rules! serialize_impl {
    () => {
        fn serialize<Ser>(&self, serializer: Ser) -> Result<Ser::Ok, Ser::Error>
        where
            Ser: serde::Serializer,
        {
            std::ops::Deref::deref(self).serialize(serializer)
        }
    };
}

// Map
impl<'a, K: Eq + Hash, V: Serialize> Serialize for mapref::multiple::RefMulti<'a, K, V> {
    serialize_impl! {}
}

impl<'a, K: Eq + Hash, V: Serialize> Serialize for mapref::multiple::RefMutMulti<'a, K, V> {
    serialize_impl! {}
}

impl<'a, K: Eq + Hash, V: Serialize> Serialize for mapref::one::Ref<'a, K, V> {
    serialize_impl! {}
}

impl<'a, K: Eq + Hash, V: Serialize> Serialize for mapref::one::RefMut<'a, K, V> {
    serialize_impl! {}
}

impl<'a, K: Eq + Hash, T: Serialize> Serialize for mapref::one::MappedRef<'a, K, T> {
    serialize_impl! {}
}

impl<'a, K: Eq + Hash, T: Serialize> Serialize for mapref::one::MappedRefMut<'a, K, T> {
    serialize_impl! {}
}

// Set
impl<'a, V: Hash + Eq + Serialize> Serialize for setref::multiple::RefMulti<'a, V> {
    serialize_impl! {}
}

impl<'a, V: Hash + Eq + Serialize> Serialize for setref::one::Ref<'a, V> {
    serialize_impl! {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::de::{self, DeserializeSeed};

    struct FakeMapAccess {
        hint: usize,
    }

    impl<'de> MapAccess<'de> for FakeMapAccess {
        type Error = de::value::Error;

        fn next_key_seed<K>(&mut self, _seed: K) -> Result<Option<K::Value>, Self::Error>
        where
            K: DeserializeSeed<'de>,
        {
            Ok(None)
        }

        fn next_value_seed<V>(&mut self, _seed: V) -> Result<V::Value, Self::Error>
        where
            V: DeserializeSeed<'de>,
        {
            unreachable!("no entries")
        }

        fn size_hint(&self) -> Option<usize> {
            Some(self.hint)
        }
    }

    struct FakeSeqAccess {
        hint: usize,
    }

    impl<'de> SeqAccess<'de> for FakeSeqAccess {
        type Error = de::value::Error;

        fn next_element_seed<T>(&mut self, _seed: T) -> Result<Option<T::Value>, Self::Error>
        where
            T: DeserializeSeed<'de>,
        {
            Ok(None)
        }

        fn size_hint(&self) -> Option<usize> {
            Some(self.hint)
        }
    }

    #[test]
    fn visit_map_does_not_preallocate_from_untrusted_size_hint() {
        // A size hint comes from the input (e.g. a length prefix), so it must
        // not drive an unbounded preallocation before any entry is read.
        // See https://github.com/xacrimon/dashmap/issues/339
        let map = DashMapVisitor::<String, String, std::collections::hash_map::RandomState>::new()
            .visit_map(FakeMapAccess { hint: 1_000_000 })
            .unwrap();
        assert!(map.is_empty());
        assert!(
            map.capacity() <= 100_000,
            "capacity {} was preallocated from the size hint",
            map.capacity()
        );
    }

    #[test]
    fn visit_seq_does_not_preallocate_from_untrusted_size_hint() {
        let set = DashSetVisitor::<String, std::collections::hash_map::RandomState>::new()
            .visit_seq(FakeSeqAccess { hint: 1_000_000 })
            .unwrap();
        assert!(set.is_empty());
        assert!(
            set.capacity() <= 200_000,
            "capacity {} was preallocated from the size hint",
            set.capacity()
        );
    }

    #[test]
    fn cautious_size_hint_bounds() {
        assert_eq!(cautious_size_hint::<(String, String)>(None), 0);
        assert_eq!(cautious_size_hint::<(String, String)>(Some(0)), 0);
        assert_eq!(cautious_size_hint::<(String, String)>(Some(3)), 3);
        assert_eq!(
            cautious_size_hint::<(String, String)>(Some(usize::MAX)),
            1024 * 1024 / core::mem::size_of::<(String, String)>()
        );
        assert_eq!(cautious_size_hint::<()>(Some(usize::MAX)), 0);
    }

    #[test]
    fn visit_map_still_reads_entries() {
        let access = de::value::MapDeserializer::<_, de::value::Error>::new(
            [("a".to_string(), 1), ("b".to_string(), 2)].into_iter(),
        );
        let map = DashMap::<String, i32>::deserialize(access).unwrap();
        assert_eq!(map.len(), 2);
        assert_eq!(*map.get("a").unwrap(), 1);
        assert_eq!(*map.get("b").unwrap(), 2);
    }

    #[test]
    fn visit_seq_still_reads_entries() {
        let access = de::value::SeqDeserializer::<_, de::value::Error>::new(
            ["a".to_string(), "b".to_string()].into_iter(),
        );
        let set = DashSet::<String>::deserialize(access).unwrap();
        assert_eq!(set.len(), 2);
        assert!(set.contains("a"));
        assert!(set.contains("b"));
    }
}
