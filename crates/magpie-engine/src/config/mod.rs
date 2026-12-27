mod blueprint;
mod schema;
mod wire;

pub use blueprint::{Blueprint, Catalog};
pub use schema::Key;
use serde::de::DeserializeOwned;
use serde_json::value::to_raw_value;
use serde_json::{Value, json};
use url::Url;
use uuid::Uuid;
use wire::Node;

pub const SCHEMA_VERSION: u64 = 1;

#[derive(Debug)]
pub enum Error {
    Json(serde_json::Error),
    WrongKind,
    UnsupportedVersion,
    InvalidBase,
    InvalidScope,
    InvalidSection,
    InvalidEntry,
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    Default,
    Blueprint,
    Global,
    Profile,
    Space,
    Site,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Ignored {
    MissingBase,
    InvalidSection,
    InvalidValue,
    OutsideScope,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Resolved<T> {
    pub value: T,
    pub layer: Layer,
    pub ignored: Vec<(Layer, Ignored)>,
}

#[derive(Default, Debug)]
pub struct Context {
    profile: Option<String>,
    space: Option<String>,
    site: Option<String>,
}

impl Context {
    pub fn new(profile: Uuid, space: Option<Uuid>, site: Option<&Url>) -> Result<Self, Error> {
        if !schema::v4(profile) || space.is_some_and(|id| !schema::v4(id)) {
            return Err(Error::InvalidScope);
        }
        let origin = site.filter(|url| matches!(url.scheme(), "https" | "http"));
        Ok(Self {
            profile: Some(format!("profile:{profile}")),
            space: space.map(|id| format!("space:{id}")),
            site: origin
                .map(|url| format!("site:{profile}:{}", url.origin().ascii_serialization())),
        })
    }

    fn name(&self, layer: Layer) -> Option<&str> {
        match layer {
            Layer::Global => Some("global"),
            Layer::Profile => self.profile.as_deref(),
            Layer::Space => self.space.as_deref(),
            Layer::Site => self.site.as_deref(),
            Layer::Default | Layer::Blueprint => None,
        }
    }
}

#[derive(Debug)]
pub struct Base {
    reference: String,
    layer: Node,
}

impl Base {
    pub fn preset(reference: &str, bytes: &[u8]) -> Result<Self, Error> {
        wire::check(bytes)?;
        Self::new(
            reference,
            "preset:",
            Node::decode(serde_json::from_slice(bytes)?, 2)?,
        )
    }

    fn new(reference: &str, prefix: &str, layer: Node) -> Result<Self, Error> {
        if !reference.starts_with(prefix) || !schema::base(reference) {
            return Err(Error::InvalidBase);
        }
        layer.object()?;
        Ok(Self {
            reference: reference.into(),
            layer,
        })
    }
}

#[derive(Debug)]
pub struct Config {
    root: Node,
    active_base: Option<String>,
    layers: Node,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            root: Node::empty(),
            active_base: None,
            layers: Node::empty(),
        }
    }
}

impl Config {
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        wire::check(bytes)?;
        let mut root = Node::decode(serde_json::from_slice(bytes)?, 5)?;
        let fields = root.object_mut()?;
        if fields.remove("kind").map(|node| node.value()).transpose()?
            != Some(json!("magpie.config"))
        {
            return Err(Error::WrongKind);
        }
        if fields
            .remove("schema_version")
            .map(|node| node.value())
            .transpose()?
            != Some(json!(SCHEMA_VERSION))
        {
            return Err(Error::UnsupportedVersion);
        }
        let active_base = match fields
            .remove("active_base")
            .ok_or(Error::InvalidBase)?
            .value()?
        {
            Value::Null => None,
            Value::String(id) if schema::base(&id) => Some(id),
            _ => return Err(Error::InvalidBase),
        };
        let layers = fields.remove("layers").ok_or(Error::InvalidSection)?;
        layers.object()?;
        Ok(Self {
            root,
            active_base,
            layers,
        })
    }

    pub fn reload(&mut self, bytes: &[u8]) -> Result<(), Error> {
        *self = Self::decode(bytes)?;
        Ok(())
    }

    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        use serde::ser::{SerializeMap, Serializer};
        let mut bytes = Vec::new();
        let mut serializer = serde_json::Serializer::pretty(&mut bytes);
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("kind", "magpie.config")?;
        map.serialize_entry("schema_version", &SCHEMA_VERSION)?;
        map.serialize_entry("active_base", &self.active_base)?;
        map.serialize_entry("layers", &self.layers)?;
        for (key, value) in self.root.object()? {
            map.serialize_entry(key, value)?;
        }
        map.end()?;
        Ok(bytes)
    }

    pub fn active_base(&self) -> Option<&str> {
        self.active_base.as_deref()
    }

    pub fn select(&mut self, base: Option<&Base>) {
        self.active_base = base.map(|base| base.reference.clone());
    }

    pub fn set(
        &mut self,
        context: &Context,
        layer: Layer,
        key: Key<'_>,
        value: Value,
    ) -> Result<(), Error> {
        let name = context.name(layer).ok_or(Error::InvalidScope)?;
        if !key.allowed(layer) || !key.valid(&value, context) {
            return Err(Error::InvalidEntry);
        }
        let mut replacement = Node::decode(&to_raw_value(&value)?, 1)?;
        let section = self
            .layers
            .object_mut()?
            .entry(name.into())
            .or_insert_with(Node::empty)
            .object_mut()?
            .entry(key.section().into())
            .or_insert_with(Node::empty);
        let entries = section.object_mut()?;
        if let (Some(Node::Object(previous)), Node::Object(next)) =
            (entries.get_mut(key.name()), &mut replacement)
        {
            previous.retain(|field, _| !key.owns(field));
            previous.append(next);
        } else {
            entries.insert(key.name().into(), replacement);
        }
        Ok(())
    }

    pub fn reset(&mut self, context: &Context, layer: Layer, key: Key<'_>) -> Result<(), Error> {
        let name = context.name(layer).ok_or(Error::InvalidScope)?;
        let layers = self.layers.object_mut()?;
        let Some(scope) = layers.get_mut(name) else {
            return Ok(());
        };
        let sections = scope.object_mut()?;
        let Some(section) = sections.get_mut(key.section()) else {
            return Ok(());
        };
        let entries = section.object_mut()?;
        if entries.remove(key.name()).is_some() && entries.is_empty() {
            sections.remove(key.section());
            if sections.is_empty() {
                layers.remove(name);
            }
        }
        Ok(())
    }

    pub fn resolve<T: DeserializeOwned>(
        &self,
        context: &Context,
        base: Option<&Base>,
        key: Key<'_>,
        default: T,
    ) -> Resolved<T> {
        let mut result = Resolved {
            value: default,
            layer: Layer::Default,
            ignored: Vec::new(),
        };
        if let Some(reference) = self.active_base() {
            match base.filter(|base| base.reference == reference) {
                Some(base) => result.apply(&base.layer, Layer::Blueprint, key, context),
                None => result
                    .ignored
                    .push((Layer::Blueprint, Ignored::MissingBase)),
            }
        }
        for layer in [Layer::Global, Layer::Profile, Layer::Space, Layer::Site] {
            let Some(name) = context.name(layer) else {
                continue;
            };
            if let Ok(Some(scope)) = self.layers.get(name) {
                result.apply(scope, layer, key, context);
            }
        }
        result
    }
}

impl<T: DeserializeOwned> Resolved<T> {
    fn apply(&mut self, scope: &Node, layer: Layer, key: Key<'_>, context: &Context) {
        let entry = scope.get(key.section()).and_then(|section| match section {
            Some(map) => map.get(key.name()),
            None => Ok(None),
        });
        let reason = match entry {
            Ok(None) => return,
            Err(_) => Ignored::InvalidSection,
            Ok(Some(_)) if !key.allowed(layer) => Ignored::OutsideScope,
            Ok(Some(node)) => {
                let parsed = node
                    .value()
                    .ok()
                    .filter(|value| key.valid(value, context))
                    .and_then(|value| serde_json::from_value(value).ok());
                if let Some(value) = parsed {
                    self.value = value;
                    self.layer = layer;
                    return;
                }
                Ignored::InvalidValue
            }
        };
        self.ignored.push((layer, reason));
    }
}
