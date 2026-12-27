mod address;
mod pattern;
mod rule;

use std::collections::HashSet;

use address::Address;
use rule::{Kind, Popup, Rule, options};

use crate::{
    captcha,
    snapshot::{self, SnapshotError},
};

#[derive(Default)]
pub struct Popups {
    source: String,
    blocking: Vec<Rule>,
    exceptions: Vec<Rule>,
}

type Key<'a> = (&'a str, Vec<&'a str>);

const BADFILTER: &str = "badfilter";
const POPUP: &str = "popup";
const OPTION_SEPARATOR: char = ',';
const COMMENT_STARTS: [char; 2] = ['!', '['];
const LINE_SEPARATOR: &str = "\n";

fn option_list(line: &str) -> Option<(&str, impl Iterator<Item = &str>)> {
    if line.starts_with(COMMENT_STARTS) {
        return None;
    }
    let (pattern, options) = options(line)?;
    Some((pattern, options.split(OPTION_SEPARATOR)))
}

fn has_option(line: &str, wanted: &str) -> bool {
    option_list(line).is_some_and(|(_, mut options)| options.any(|option| option == wanted))
}

fn key(line: &str) -> Option<Key<'_>> {
    let (pattern, options) = option_list(line)?;
    let mut kept: Vec<&str> = options.filter(|option| *option != BADFILTER).collect();
    kept.sort_unstable();
    Some((pattern, kept))
}

impl Popups {
    fn from_lines<'a>(lines: impl Iterator<Item = &'a str>) -> Self {
        let mut popups = Self::default();
        let mut kept = Vec::new();
        for (line, (kind, rule)) in lines.filter_map(|line| Some((line, Rule::parse(line)?))) {
            kept.push(line);
            match kind {
                Kind::Block => popups.blocking.push(rule),
                Kind::Exception => popups.exceptions.push(rule),
            }
        }
        popups.source = kept.join(LINE_SEPARATOR);
        popups
    }

    pub(crate) fn extract<'a>(lists: impl IntoIterator<Item = &'a str>) -> Self {
        let (badfilters, rules): (Vec<&str>, Vec<&str>) = lists
            .into_iter()
            .flat_map(str::lines)
            .map(str::trim)
            .filter(|line| has_option(line, POPUP))
            .partition(|line| has_option(line, BADFILTER));
        let cancelled: HashSet<Key> = badfilters.into_iter().filter_map(key).collect();
        let active = rules
            .into_iter()
            .filter(|line| key(line).is_none_or(|key| !cancelled.contains(&key)));
        Self::from_lines(active)
    }

    pub(crate) fn parse(source: &str) -> Self {
        Self::from_lines(source.lines())
    }

    pub fn from_snapshot(snapshot: &[u8]) -> Result<Self, SnapshotError> {
        let (source, ..) = snapshot::split(snapshot)?;
        Ok(Self::parse(source))
    }

    pub(crate) fn source(&self) -> &str {
        &self.source
    }

    pub fn blocks(&self, target: &str, opener: &str) -> bool {
        if captcha::exempt(target) || captcha::exempt(opener) {
            return false;
        }
        let Some(opener) = Address::web(opener) else {
            return false;
        };
        let popup = Popup {
            target: Address::any(target),
            opener,
        };
        let applies = |rule: &Rule| rule.applies(&popup);
        self.blocking.iter().any(applies) && !self.exceptions.iter().any(applies)
    }
}
