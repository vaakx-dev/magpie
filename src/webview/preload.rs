use windows::core::Result;

use super::{native::Native, script::Slot};
use crate::config::Switch;

const SCRIPT: &str = include_str!("preload.js");

#[derive(Default)]
pub struct Preloading {
    script: Slot,
    blocked: Option<Switch>,
}

impl Preloading {
    pub fn apply(&mut self, native: &Native, blocked: Switch) -> Result<()> {
        if self.blocked.replace(blocked) == Some(blocked) {
            return Ok(());
        }
        match blocked {
            Switch::On => native.fill(&self.script, SCRIPT),
            Switch::Off => self.script.clear(&native.webview),
        }
    }
}
