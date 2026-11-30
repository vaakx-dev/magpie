use windows::core::{HSTRING, Result};

use super::{native::Native, script::Slot};
use magpie_engine::focus::Focus as Rules;

#[derive(Default)]
pub struct Focus {
    script: Slot,
    applied: Option<Rules>,
}

impl Focus {
    pub fn apply(&mut self, native: &Native, rules: &Rules) -> Result<()> {
        if self.applied.as_ref() == Some(rules) {
            return Ok(());
        }
        self.applied = Some(rules.clone());
        unsafe {
            native
                .webview
                .ExecuteScript(&HSTRING::from(rules.update()), None)
        }?;
        native.fill(&self.script, &rules.script())
    }
}
