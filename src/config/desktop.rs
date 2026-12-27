use super::{Layout, Side, Sidebar, Switch};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chrome {
    Left,
    Right,
    Top,
    Zen,
}

impl Layout {
    pub fn chrome(self) -> Chrome {
        match (self.sidebar, self.top_bar, self.sidebar_side) {
            (Sidebar::Hidden, Switch::On, _) => Chrome::Top,
            (Sidebar::Hidden, Switch::Off, _) => Chrome::Zen,
            (_, _, Side::Left) => Chrome::Left,
            (_, _, Side::Right) => Chrome::Right,
        }
    }

    pub fn set_chrome(&mut self, mode: Chrome) {
        self.sidebar = match mode {
            Chrome::Left | Chrome::Right => Sidebar::Shown,
            Chrome::Top | Chrome::Zen => Sidebar::Hidden,
        };
        self.top_bar = Switch::from(mode == Chrome::Top);
        self.sidebar_side = match mode {
            Chrome::Left => Side::Left,
            Chrome::Right => Side::Right,
            _ => self.sidebar_side,
        };
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Block {
    Favorites,
    Pinned,
    Today,
    Player,
    Library,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    NewTab,
    NewWindow,
    Private,
    History,
    Bookmarks,
    Closed,
    Downloads,
    Passwords,
    Split,
    Find,
    Reader,
    Print,
    Save,
    Tools,
    Shield,
    Dark,
    Zapper,
    Clear,
    Settings,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order<T>(Vec<(T, bool)>);

impl<T: Copy + Eq> Order<T> {
    fn complete(&mut self, defaults: &[T]) {
        let mut seen = Vec::new();
        self.0.retain(|(item, _)| {
            if seen.contains(item) {
                return false;
            }
            seen.push(*item);
            true
        });
        self.0.extend(
            defaults
                .iter()
                .filter(|item| !seen.contains(item))
                .map(|item| (*item, false)),
        );
    }

    pub fn entries(&self) -> impl Iterator<Item = (T, bool)> + '_ {
        self.0.iter().copied()
    }

    pub(super) fn replace_subset(&mut self, entries: &[(T, bool)]) {
        let mut replacements = entries.iter();
        for entry in &mut self.0 {
            if entries.iter().any(|(item, _)| *item == entry.0)
                && let Some(replacement) = replacements.next()
            {
                *entry = *replacement;
            }
        }
    }

    pub fn toggle(&mut self, item: T) {
        if let Some((_, flag)) = self.0.iter_mut().find(|(id, _)| *id == item) {
            *flag = !*flag;
        }
    }

    pub fn move_by(&mut self, item: T, step: isize) {
        let Some(index) = self.0.iter().position(|(id, _)| *id == item) else {
            return;
        };
        let next = index.saturating_add_signed(step).min(self.0.len() - 1);
        self.0.swap(index, next);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shift {
    #[default]
    Peek,
    Split,
    Background,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    Peek,
    Split,
    Background,
    Foreground,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Input {
    pub shift: Shift,
    pub middle_foreground: bool,
    pub keys: std::collections::BTreeMap<String, String>,
}

impl Input {
    pub fn resolve(&self, shift: bool, middle: bool) -> Click {
        match (middle, shift, self.shift) {
            (true, _, _) if self.middle_foreground => Click::Foreground,
            (true, _, _) | (_, false, _) => Click::Background,
            (_, _, Shift::Peek) => Click::Peek,
            (_, _, Shift::Split) => Click::Split,
            (_, _, Shift::Background) => Click::Background,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Desktop {
    inset: i32,
    radius: i32,
    pub blocks: Order<Block>,
    pub actions: Order<Action>,
    pub input: Input,
}

impl Default for Desktop {
    fn default() -> Self {
        let mut desktop = Self {
            inset: 6,
            radius: 8,
            blocks: Order(Vec::new()),
            actions: Order(Vec::new()),
            input: Input::default(),
        };
        desktop.normalize();
        desktop
    }
}

impl Desktop {
    pub fn inset(&self) -> i32 {
        self.inset
    }
    pub fn radius(&self) -> i32 {
        self.radius
    }
    pub fn geometry(&mut self, inset: i32, radius: i32) {
        self.inset = inset.clamp(0, 12);
        self.radius = radius.clamp(0, 16);
    }
    fn normalize(&mut self) {
        use Action::*;
        use Block::*;
        self.geometry(self.inset, self.radius);
        self.blocks
            .complete(&[Favorites, Pinned, Today, Player, Library]);
        self.actions.complete(&[
            NewTab, NewWindow, Private, History, Bookmarks, Closed, Downloads, Passwords, Split,
            Find, Reader, Print, Save, Tools, Shield, Dark, Zapper, Clear, Settings,
        ]);
    }
    pub(super) fn parse(&mut self, text: &str) {
        if let Ok(mut value) = serde_json::from_str::<Self>(text) {
            value.normalize();
            *self = value;
        }
    }
}
