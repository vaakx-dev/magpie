use crate::storage::session::TabId;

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

#[derive(Debug, Default)]
pub struct Player {
    held: Option<TabId>,
    title: Option<Measured>,
    subtitle: Option<Measured>,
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

    pub fn hold(&mut self, tab: TabId) {
        self.held = Some(tab);
    }

    pub fn release(&mut self) {
        self.held = None;
    }

    pub fn activated(&mut self, tab: TabId) {
        if self.held == Some(tab) {
            self.release();
        }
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
