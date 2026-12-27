use magpie_engine::{
    action::{ActionId, Host, Surface},
    config::{Blueprint, Catalog, Config, Context, Error, Key, Layer},
};
use serde_json::json;

use super::{
    Choosable, Layout, Settings, Side, Theme,
    desktop::{Action, Desktop},
};

const THEME: Key<'static> = Key::Value("appearance.theme");
const SIDE: Key<'static> = Key::Value("chrome.sidebar_side");
const ACTIONS: &[(Action, ActionId)] = &[
    (Action::NewTab, ActionId::NewTab),
    (Action::History, ActionId::History),
    (Action::Bookmarks, ActionId::Bookmarks),
    (Action::Downloads, ActionId::Downloads),
    (Action::Split, ActionId::Split),
    (Action::Find, ActionId::Find),
    (Action::Reader, ActionId::Reader),
    (Action::Shield, ActionId::Shield),
    (Action::Settings, ActionId::Settings),
];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Draft {
    pub theme: Theme,
    pub layout: Layout,
    pub desktop: Desktop,
}

fn with_catalog<T>(use_catalog: impl FnOnce(&Catalog) -> T) -> T {
    let mut slots = Vec::new();
    let mut placements = Vec::new();
    for (_, action) in ACTIONS {
        let spec = action.spec();
        slots.push(spec.id);
        for (name, surface) in [("menu", Surface::BurgerMenu), ("toolbar", Surface::Toolbar)] {
            if spec.supports(Host::Desktop, surface) {
                placements.push((name, spec.id));
            }
        }
    }
    use_catalog(&Catalog {
        slots: &slots,
        placements: &placements,
        ..Catalog::default()
    })
}

fn menu(blueprint: &Blueprint) -> Result<Vec<(Action, bool)>, Error> {
    let mut pending = Vec::new();
    for &(action, id) in ACTIONS {
        let name = id.spec().id;
        let Some(slot) = blueprint.entry(Key::Slot(name)) else {
            continue;
        };
        if slot["state"] != "place" {
            continue;
        }
        if slot["action"] != name {
            return Err(Error::InvalidEntry);
        }
        pending.push((
            name,
            slot["after"].as_str(),
            (action, slot["surface"] == "toolbar"),
        ));
    }
    let mut order = Vec::new();
    let mut anchor = None;
    while !pending.is_empty() {
        let Some(index) = pending.iter().position(|(_, after, _)| *after == anchor) else {
            return Err(Error::InvalidEntry);
        };
        let (name, _, entry) = pending.remove(index);
        order.push(entry);
        anchor = Some(name);
    }
    Ok(order)
}

impl Draft {
    pub fn new(settings: &Settings) -> Self {
        Self {
            theme: settings.theme,
            layout: settings.layout,
            desktop: settings.desktop.clone(),
        }
    }

    pub fn apply(self, settings: &mut Settings) {
        settings.theme = self.theme;
        settings.layout = self.layout;
        settings.desktop = self.desktop;
    }

    pub fn export(&self) -> Result<Vec<u8>, Error> {
        let mut config = Config::default();
        let context = Context::default();
        let mut put = |key, value| config.set(&context, Layer::Global, key, value);
        put(THEME, json!(self.theme.label().to_ascii_lowercase()))?;
        put(
            SIDE,
            json!(self.layout.sidebar_side.label().to_ascii_lowercase()),
        )?;
        let mut after = None;
        for (action, toolbar) in self.desktop.actions.entries() {
            let Some((_, id)) = ACTIONS.iter().find(|(item, _)| *item == action) else {
                continue;
            };
            let name = id.spec().id;
            let surface = if toolbar { "toolbar" } else { "menu" };
            put(
                Key::Slot(name),
                json!({"state":"place", "surface":surface, "action":name,"after":after}),
            )?;
            after = Some(name);
        }
        with_catalog(|catalog| Blueprint::export(&config, &context, Layer::Global, catalog))?
            .encode()
    }

    pub fn preview(&self, bytes: &[u8]) -> Result<Self, Error> {
        let blueprint = with_catalog(|catalog| Blueprint::decode(bytes, catalog))?;
        let mut draft = self.clone();
        if let Some(theme) = blueprint
            .entry(THEME)
            .and_then(|v| v.as_str())
            .and_then(Theme::parse)
        {
            draft.theme = theme;
        }
        if let Some(side) = blueprint
            .entry(SIDE)
            .and_then(|v| v.as_str())
            .and_then(Side::parse)
        {
            draft.layout.sidebar_side = side;
        }
        draft.desktop.actions.replace_subset(&menu(&blueprint)?);
        Ok(draft)
    }
}
