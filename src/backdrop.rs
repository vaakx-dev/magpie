use std::collections::HashMap;

use serde::Deserialize;
use url::Url;

use crate::darkmode::Mode;
use magpie_engine::blocker::web_site;

const DARK_LIMIT: f32 = 0.5;
const RED_WEIGHT: f32 = 0.2126;
const GREEN_WEIGHT: f32 = 0.7152;
const BLUE_WEIGHT: f32 = 0.0722;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct Backdrop {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Surfaces {
    pub theme: Backdrop,
    pub dark: Backdrop,
}

#[derive(Clone, Debug, Default)]
pub struct Backdrops(HashMap<String, Backdrop>);

impl Backdrop {
    pub const fn from_rgba(rgba: u32) -> Self {
        let [red, green, blue, _] = rgba.to_be_bytes();
        Self { red, green, blue }
    }

    fn brightness(self) -> f32 {
        let weighted = RED_WEIGHT * f32::from(self.red)
            + GREEN_WEIGHT * f32::from(self.green)
            + BLUE_WEIGHT * f32::from(self.blue);
        weighted / f32::from(u8::MAX)
    }

    fn dark(self) -> bool {
        self.brightness() < DARK_LIMIT
    }
}

impl Backdrops {
    pub fn remember(&mut self, page: &Url, measured: Backdrop) {
        if let Some(site) = web_site(page) {
            self.0.insert(site, measured);
        }
    }

    fn remembered(&self, page: &Url) -> Option<Backdrop> {
        web_site(page).and_then(|site| self.0.get(&site).copied())
    }

    pub fn choose(&self, page: &Url, dark_mode: Mode, surfaces: Surfaces) -> Backdrop {
        match (dark_mode, self.remembered(page)) {
            (Mode::Forced, _) => surfaces.dark,
            (Mode::Auto, Some(measured)) if measured.dark() => measured,
            (Mode::Auto, _) => surfaces.dark,
            (Mode::Off, Some(measured)) => measured,
            (Mode::Off, None) => surfaces.theme,
        }
    }
}
