use windows::core::{HSTRING, Result};

use super::{native::Native, script::Slot};
use crate::config::Switch;

const SCRIPT: &str = include_str!("background.js");

#[derive(Default)]
pub struct BackgroundPlay {
    script: Slot,
    applied: Option<Switch>,
}

fn source(play: Switch) -> String {
    format!("({SCRIPT})({});", play.on())
}

impl BackgroundPlay {
    pub fn apply(&mut self, native: &Native, play: Switch) -> Result<()> {
        if self.applied.replace(play) == Some(play) {
            return Ok(());
        }
        let source = source(play);
        unsafe { native.webview.ExecuteScript(&HSTRING::from(&source), None) }?;
        match play {
            Switch::On => native.fill(&self.script, &source),
            Switch::Off => self.script.clear(&native.webview),
        }
    }
}
