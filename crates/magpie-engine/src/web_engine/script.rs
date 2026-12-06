use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ScriptId(String);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum InjectionTiming {
    #[default]
    DocumentStart,
    DocumentEnd,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptInjection {
    pub source: String,
    pub timing: InjectionTiming,
}

impl ScriptId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
