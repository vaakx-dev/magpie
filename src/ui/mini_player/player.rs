use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    sync::Arc,
};

use gpui::{Bounds, Image, Pixels};

use crate::storage::session::TabId;

const MAX_ARTWORK_CACHE: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub tab: TabId,
    pub playing: bool,
}

#[derive(Debug, PartialEq)]
struct Measured {
    text: String,
    width_px: f32,
}

#[derive(Default)]
pub struct Player {
    held: Option<TabId>,
    selected: Option<TabId>,
    title: Option<Measured>,
    subtitle: Option<Measured>,
    artwork: Rc<RefCell<HashMap<String, Option<Arc<Image>>>>>,
    seek_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}

fn measure(slot: &mut Option<Measured>, text: &str, width_px: f32) -> bool {
    if slot
        .as_ref()
        .is_some_and(|saved| saved.text == text && saved.width_px == width_px)
    {
        return false;
    }
    *slot = Some(Measured {
        text: text.to_owned(),
        width_px,
    });
    true
}

fn measured_width(slot: &Option<Measured>, text: &str) -> Option<f32> {
    slot.as_ref()
        .filter(|saved| saved.text == text)
        .map(|saved| saved.width_px)
}

impl Player {
    pub fn shown(&self, candidates: &[Candidate], active: Option<TabId>) -> Option<TabId> {
        let mut background = candidates
            .iter()
            .filter(|candidate| Some(candidate.tab) != active);
        if let Some(selected) = self.selected
            && background
                .clone()
                .any(|candidate| candidate.tab == selected)
        {
            return Some(selected);
        }
        let held = background
            .clone()
            .find(|candidate| Some(candidate.tab) == self.held);
        let playing = background.find(|candidate| candidate.playing);
        match (held, playing) {
            (Some(held), _) if held.playing => Some(held.tab),
            (_, Some(playing)) => Some(playing.tab),
            (held, None) => held.map(|held| held.tab),
        }
    }

    pub fn position(
        &self,
        candidates: &[Candidate],
        active: Option<TabId>,
    ) -> Option<(usize, usize)> {
        let shown = self.shown(candidates, active)?;
        let background: Vec<TabId> = candidates
            .iter()
            .filter(|candidate| Some(candidate.tab) != active)
            .map(|candidate| candidate.tab)
            .collect();
        let index = background.iter().position(|tab| *tab == shown)?;
        Some((index + 1, background.len()))
    }

    pub fn cycle(
        &mut self,
        candidates: &[Candidate],
        active: Option<TabId>,
        step: isize,
    ) -> Option<TabId> {
        let background: Vec<TabId> = candidates
            .iter()
            .filter(|candidate| Some(candidate.tab) != active)
            .map(|candidate| candidate.tab)
            .collect();
        if background.len() <= 1 {
            return None;
        }
        let current = self
            .shown(candidates, active)
            .and_then(|tab| background.iter().position(|candidate| *candidate == tab))
            .unwrap_or(0);
        let len = background.len() as isize;
        let next = ((current as isize + step).rem_euclid(len)) as usize;
        let tab = background[next];
        self.selected = Some(tab);
        self.held = Some(tab);
        Some(tab)
    }

    pub fn hold(&mut self, tab: TabId) {
        self.held = Some(tab);
    }

    pub fn release(&mut self) {
        self.held = None;
        self.selected = None;
    }

    pub fn activated(&mut self, tab: TabId) {
        if self.held == Some(tab) {
            self.held = None;
        }
        if self.selected == Some(tab) {
            self.selected = None;
        }
    }

    pub fn artwork_cache(&self) -> Rc<RefCell<HashMap<String, Option<Arc<Image>>>>> {
        Rc::clone(&self.artwork)
    }

    pub fn artwork_entry(&self, url: &str) -> Option<Option<Arc<Image>>> {
        self.artwork.borrow().get(url).cloned()
    }

    pub fn begin_artwork(&self, url: &str) -> bool {
        let mut cache = self.artwork.borrow_mut();
        if cache.contains_key(url) {
            return false;
        }
        if cache.len() >= MAX_ARTWORK_CACHE {
            cache.clear();
        }
        cache.insert(url.to_owned(), None);
        true
    }

    pub fn seek_bounds(&self) -> Rc<Cell<Option<Bounds<Pixels>>>> {
        Rc::clone(&self.seek_bounds)
    }

    pub fn title_px(&self, text: &str) -> Option<f32> {
        measured_width(&self.title, text)
    }

    pub fn subtitle_px(&self, text: &str) -> Option<f32> {
        measured_width(&self.subtitle, text)
    }

    pub fn measure_title(&mut self, text: &str, width_px: f32) -> bool {
        measure(&mut self.title, text, width_px)
    }

    pub fn measure_subtitle(&mut self, text: &str, width_px: f32) -> bool {
        measure(&mut self.subtitle, text, width_px)
    }
}
