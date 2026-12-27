use super::{Store, permissions::Origin, profile::ProfileId};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub(super) const FILE: &str = "hidden-elements.json";
const LIMIT: usize = 128;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Rules(HashMap<ProfileId, HashMap<Origin, Vec<String>>>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    Hide(String),
    Undo,
    Reset,
}

fn identifier(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn valid(selector: &str) -> bool {
    if selector.is_empty() || selector.len() > 512 {
        return false;
    }
    let mut parts = selector.split('>').peekable();
    for index in 0..12 {
        let Some(part) = parts.next() else {
            return true;
        };
        if index == 0
            && let Some(id) = part.strip_prefix('#')
        {
            if !identifier(id) {
                return false;
            }
            continue;
        }
        let Some((tag, position)) = part.split_once(":nth-of-type(") else {
            return false;
        };
        if !identifier(tag)
            || matches!(
                tag,
                "html"
                    | "body"
                    | "head"
                    | "script"
                    | "style"
                    | "input"
                    | "textarea"
                    | "select"
                    | "iframe"
                    | "form"
            )
        {
            return false;
        }
        let Some(n) = position.strip_suffix(')') else {
            return false;
        };
        if !n.bytes().all(|b| b.is_ascii_digit()) || !matches!(n.parse::<u32>(), Ok(1..=100000)) {
            return false;
        }
    }
    parts.next().is_none()
}

impl Rules {
    pub(super) fn sanitize(&mut self) {
        for sites in self.0.values_mut() {
            for rules in sites.values_mut() {
                rules.retain(|s| valid(s));
                rules.truncate(LIMIT);
            }
        }
    }
}

impl Store {
    pub fn selectors(&self, profile: &ProfileId, origin: &Origin) -> Vec<String> {
        self.zapper
            .borrow()
            .0
            .get(profile)
            .and_then(|sites| sites.get(origin))
            .cloned()
            .unwrap_or_default()
    }

    pub fn change_selectors(&self, profile: &ProfileId, origin: &Origin, edit: Edit) -> bool {
        if !matches!(
            origin.as_str().split_once("://"),
            Some(("http" | "https", _))
        ) {
            return false;
        }
        let mut all = self.zapper.borrow_mut();
        let sites = all.0.entry(profile.clone()).or_default();
        match edit {
            Edit::Hide(selector) if valid(&selector) => {
                let rules = sites.entry(origin.clone()).or_default();
                if rules.len() >= LIMIT || rules.contains(&selector) {
                    return false;
                }
                rules.push(selector);
            }
            Edit::Hide(_) => return false,
            Edit::Undo => {
                let Some(rules) = sites.get_mut(origin) else {
                    return false;
                };
                if rules.pop().is_none() {
                    return false;
                }
                if rules.is_empty() {
                    sites.remove(origin);
                }
            }
            Edit::Reset => {
                if sites.remove(origin).is_none() {
                    return false;
                }
            }
        }
        if !self.role().private() {
            self.save_json(FILE, all.clone());
        }
        true
    }
}
