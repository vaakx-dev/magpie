use std::collections::{BTreeMap, HashSet};
use std::fmt;

use serde::Serialize;
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::Value;
use serde_json::value::RawValue;

use super::Error;

struct Checked;

impl<'de> Deserialize<'de> for Checked {
    fn deserialize<D: Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
        decoder.deserialize_any(Self)
    }
}

impl<'de> Visitor<'de> for Checked {
    type Value = Self;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("JSON without duplicate keys")
    }

    fn visit_unit<E>(self) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_bool<E>(self, _: bool) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_str<E>(self, _: &str) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_u64<E>(self, _: u64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_i64<E>(self, _: i64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_f64<E>(self, _: f64) -> Result<Self, E> {
        Ok(self)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut array: A) -> Result<Self, A::Error> {
        while array.next_element::<Self>()?.is_some() {}
        Ok(self)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self, A::Error> {
        let mut keys = HashSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if !keys.insert(key) {
                return Err(de::Error::custom("duplicate key"));
            }
            map.next_value::<Self>()?;
        }
        Ok(self)
    }
}

pub(super) fn check(bytes: &[u8]) -> Result<(), Error> {
    serde_json::from_slice::<Checked>(bytes)?;
    Ok(())
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub(super) enum Node {
    Object(BTreeMap<String, Node>),
    Raw(Box<RawValue>),
}

impl Node {
    pub fn empty() -> Self {
        Self::Object(BTreeMap::new())
    }

    pub fn decode(raw: &RawValue, levels: usize) -> Result<Self, Error> {
        if levels == 0 || !raw.get().starts_with('{') {
            return Ok(Self::Raw(raw.to_owned()));
        }
        let members: BTreeMap<String, &RawValue> = serde_json::from_str(raw.get())?;
        let mut children = BTreeMap::new();
        for (key, child) in members {
            children.insert(key, Self::decode(child, levels - 1)?);
        }
        Ok(Self::Object(children))
    }

    pub fn object(&self) -> Result<&BTreeMap<String, Self>, Error> {
        match self {
            Self::Object(map) => Ok(map),
            Self::Raw(_) => Err(Error::InvalidSection),
        }
    }

    pub fn object_mut(&mut self) -> Result<&mut BTreeMap<String, Self>, Error> {
        match self {
            Self::Object(map) => Ok(map),
            Self::Raw(_) => Err(Error::InvalidSection),
        }
    }

    pub fn get(&self, key: &str) -> Result<Option<&Self>, Error> {
        Ok(self.object()?.get(key))
    }

    pub fn value(&self) -> Result<Value, Error> {
        Ok(serde_json::to_value(self)?)
    }
}
