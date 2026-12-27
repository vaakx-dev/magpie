use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{Base, Config, Context, Error, Key, Layer, Node, SCHEMA_VERSION, schema, wire};

#[derive(Default)]
pub struct Catalog<'a> {
    pub palettes: &'a [&'a str],
    pub slots: &'a [&'a str],
    pub placements: &'a [(&'a str, &'a str)],
    pub bindings: &'a [(&'a str, &'a str)],
    pub boost_packs: &'a [&'a str],
    pub search_providers: &'a [&'a str],
}

#[derive(Debug)]
pub struct Blueprint {
    public: Value,
}

fn entries<'a>(
    document: &'a Value,
    section: &str,
) -> impl Iterator<Item = (&'a String, &'a Value)> {
    document
        .get(section)
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
}

fn binding(catalog: &Catalog<'_>, id: &str, value: &Value) -> Option<Value> {
    if !Key::Binding(id).valid(value, &Context::default()) {
        return None;
    }
    if value.get("state")? == "unbind" {
        return catalog
            .bindings
            .iter()
            .any(|(key, _)| *key == id)
            .then(|| json!({"state":"unbind"}));
    }
    let action = value.get("action")?.as_str()?;
    catalog
        .bindings
        .contains(&(id, action))
        .then(|| json!({"state":"bind", "action":action}))
}

fn ordinal(id: &str) -> Option<usize> {
    id.strip_prefix("local.")?.parse().ok()
}

fn local_slot(id: &str) -> bool {
    schema::uuid(id) || ordinal(id).is_some()
}

fn public_slots<'a>(source: &'a Value, catalog: &Catalog<'_>) -> Vec<(&'a str, Value)> {
    let mut slots = BTreeMap::new();
    let mut dependents: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (id, value) in entries(source, "slots") {
        let id = id.as_str();
        if !local_slot(id) && !catalog.slots.contains(&id) {
            continue;
        }
        let Some(safe) = slot(catalog, id, value) else {
            continue;
        };
        if let Some(anchor) = safe.get("after").and_then(Value::as_str)
            && (local_slot(anchor) || !catalog.slots.contains(&anchor))
        {
            dependents.entry(anchor.to_owned()).or_default().push(id);
        }
        slots.insert(id, safe);
    }
    let mut missing: Vec<_> = dependents
        .keys()
        .filter(|id| !slots.contains_key(id.as_str()))
        .cloned()
        .collect();
    while let Some(anchor) = missing.pop() {
        if let Some(children) = dependents.remove(&anchor) {
            for id in children {
                slots.remove(id);
                missing.push(id.to_owned());
            }
        }
    }
    let mut slots: Vec<_> = slots.into_iter().collect();
    slots.sort_by_key(|(id, _)| ordinal(id));
    slots
}

fn slot(catalog: &Catalog<'_>, id: &str, value: &Value) -> Option<Value> {
    if !Key::Slot(id).valid(value, &Context::default()) {
        return None;
    }
    if value.get("state")? == "hide" {
        return Some(json!({"state":"hide"}));
    }
    let surface = value.get("surface")?.as_str()?;
    let action = value.get("action")?.as_str()?;
    if !catalog.placements.contains(&(surface, action)) {
        return None;
    }
    let after = value.get("after")?;
    Some(json!({"state":"place", "surface":surface, "action":action, "after":after}))
}

impl Blueprint {
    pub const EXTENSION: &'static str = ".magpie-blueprint.json";

    pub fn decode(bytes: &[u8], catalog: &Catalog<'_>) -> Result<Self, Error> {
        wire::check(bytes)?;
        let source: Value = serde_json::from_slice(bytes)?;
        if source.get("kind") != Some(&json!("magpie.blueprint")) {
            return Err(Error::WrongKind);
        }
        if source.get("schema_version") != Some(&json!(SCHEMA_VERSION)) {
            return Err(Error::UnsupportedVersion);
        }
        Ok(Self::project(&source, catalog))
    }

    pub fn export(
        config: &Config,
        context: &Context,
        layer: Layer,
        catalog: &Catalog<'_>,
    ) -> Result<Self, Error> {
        let name = context.name(layer).ok_or(Error::InvalidScope)?;
        let source = match config.layers.get(name)? {
            Some(node) => {
                node.object()?;
                node.value()?
            }
            None => json!({}),
        };
        Ok(Self::project(&source, catalog))
    }

    fn project(source: &Value, catalog: &Catalog<'_>) -> Self {
        let mut public = json!({"kind":"magpie.blueprint", "schema_version":SCHEMA_VERSION});
        for (id, value) in entries(source, "values") {
            let allowed = match id.as_str() {
                "appearance.theme"
                | "chrome.sidebar_side"
                | "chrome.address_edge"
                | "chrome.menu_style" => true,
                "appearance.palette" => value
                    .as_str()
                    .is_some_and(|name| catalog.palettes.contains(&name)),
                _ => false,
            };
            if allowed && Key::Value(id).valid(value, &Context::default()) {
                public["values"][id] = value.clone();
            }
        }
        for (id, value) in entries(source, "bindings") {
            if let Some(safe) = binding(catalog, id, value) {
                public["bindings"][id] = safe;
            }
        }
        let slots = public_slots(source, catalog);
        let mut aliases = BTreeMap::new();
        for &(id, _) in &slots {
            if local_slot(id) {
                aliases.insert(id, format!("local.{}", aliases.len() + 1));
            }
        }
        for (id, mut value) in slots {
            let name = aliases.get(id).map_or(id, String::as_str);
            if let Some(alias) = value
                .get("after")
                .and_then(Value::as_str)
                .and_then(|anchor| aliases.get(anchor))
            {
                value["after"] = json!(alias);
            }
            public["slots"][name] = value;
        }
        for (section, allowed) in [
            ("boost_packs", catalog.boost_packs),
            ("search_providers", catalog.search_providers),
        ] {
            let Some(ids) = source.get(section).and_then(Value::as_array) else {
                continue;
            };
            let supported: Vec<_> = ids
                .iter()
                .filter_map(Value::as_str)
                .filter(|id| allowed.contains(id))
                .collect();
            if !supported.is_empty() {
                public[section] = json!(supported);
            }
        }
        Self { public }
    }

    pub fn entry(&self, key: Key<'_>) -> Option<&Value> {
        self.public.get(key.section())?.get(key.name())
    }

    pub fn encode(&self) -> Result<Vec<u8>, Error> {
        Ok(serde_json::to_vec_pretty(&self.public)?)
    }

    pub fn as_base(&self, reference: &str) -> Result<Base, Error> {
        let bytes = self.encode()?;
        Base::new(
            reference,
            "blueprint:",
            Node::decode(serde_json::from_slice(&bytes)?, 2)?,
        )
    }
}
