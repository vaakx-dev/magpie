use crate::host::within;

use super::{
    address::Address,
    pattern::{Case, Pattern},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Block,
    Exception,
}

#[derive(Clone, Copy)]
enum Party {
    Any,
    First,
    Third,
    StrictThird,
}

enum Domain {
    Name(String),
    Entity(String),
}

#[derive(Default)]
struct Domains {
    included: Vec<Domain>,
    excluded: Vec<Domain>,
}

struct Options {
    popup: bool,
    party: Party,
    case: Case,
    openers: Domains,
    targets: Domains,
}

pub(super) struct Popup {
    pub target: Address,
    pub opener: Address,
}

pub(super) struct Rule {
    pattern: Pattern,
    party: Party,
    openers: Domains,
    targets: Domains,
}

const EXCEPTION_PREFIX: &str = "@@";
const OPTIONS_START: char = '$';
const OPTION_SEPARATOR: char = ',';
const DOMAIN_SEPARATOR: char = '|';
const NEGATION: char = '~';
const ENTITY_SUFFIX: &str = ".*";
const REGEX_DOMAIN_START: char = '/';
const OTHER_TYPES: [&str; 16] = [
    "doc",
    "document",
    "frame",
    "subdocument",
    "script",
    "xhr",
    "xmlhttprequest",
    "image",
    "stylesheet",
    "css",
    "font",
    "media",
    "object",
    "other",
    "ping",
    "websocket",
];

impl Party {
    fn fits(self, popup: &Popup) -> bool {
        let same_site = popup.target.domain() == popup.opener.domain();
        match self {
            Self::Any => true,
            Self::First => same_site,
            Self::Third => !same_site,
            Self::StrictThird => popup.target.host() != popup.opener.host(),
        }
    }
}

impl Domain {
    fn parse(entry: &str) -> Option<Self> {
        if entry.is_empty() || entry.starts_with(REGEX_DOMAIN_START) {
            return None;
        }
        let entry = entry.to_ascii_lowercase();
        Some(match entry.strip_suffix(ENTITY_SUFFIX) {
            Some(name) => Self::Entity(name.to_owned()),
            None => Self::Name(entry),
        })
    }

    fn matches(&self, address: &Address) -> bool {
        match self {
            Self::Name(name) => within(address.host(), name),
            Self::Entity(name) => within(address.host_without_suffix(), name),
        }
    }
}

impl Domains {
    fn parse(list: &str) -> Option<Self> {
        let mut domains = Self::default();
        for entry in list.split(DOMAIN_SEPARATOR) {
            match entry.strip_prefix(NEGATION) {
                Some(excluded) => domains.excluded.push(Domain::parse(excluded)?),
                None => domains.included.push(Domain::parse(entry)?),
            }
        }
        Some(domains)
    }

    fn allow(&self, address: &Address) -> bool {
        let matches = |domain: &Domain| domain.matches(address);
        !self.excluded.iter().any(matches)
            && (self.included.is_empty() || self.included.iter().any(matches))
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            popup: false,
            party: Party::Any,
            case: Case::Insensitive,
            openers: Domains::default(),
            targets: Domains::default(),
        }
    }
}

impl Options {
    fn parse(text: &str) -> Option<Self> {
        let mut options = Self::default();
        for option in text.split(OPTION_SEPARATOR) {
            options.apply(option)?;
        }
        options.popup.then_some(options)
    }

    fn apply(&mut self, option: &str) -> Option<()> {
        match option {
            "popup" => self.popup = true,
            "third-party" | "3p" | "~first-party" | "~1p" => self.party = Party::Third,
            "first-party" | "1p" | "~third-party" | "~3p" => self.party = Party::First,
            "strict3p" | "strict-third-party" => self.party = Party::StrictThird,
            "match-case" => self.case = Case::Sensitive,
            other if OTHER_TYPES.contains(&other) => {}
            other => match other.split_once('=')? {
                ("domain" | "from", list) => self.openers = Domains::parse(list)?,
                ("to", list) => self.targets = Domains::parse(list)?,
                _ => return None,
            },
        }
        Some(())
    }
}

pub(super) fn options(line: &str) -> Option<(&str, &str)> {
    line.rsplit_once(OPTIONS_START)
}

impl Rule {
    pub fn parse(line: &str) -> Option<(Kind, Self)> {
        let (kind, body) = match line.strip_prefix(EXCEPTION_PREFIX) {
            Some(body) => (Kind::Exception, body),
            None => (Kind::Block, line),
        };
        let (pattern, options) = options(body)?;
        let Options {
            party,
            case,
            openers,
            targets,
            ..
        } = Options::parse(options)?;
        let rule = Self {
            pattern: Pattern::parse(pattern, case)?,
            party,
            openers,
            targets,
        };
        Some((kind, rule))
    }

    pub fn applies(&self, popup: &Popup) -> bool {
        self.party.fits(popup)
            && self.openers.allow(&popup.opener)
            && self.targets.allow(&popup.target)
            && self.pattern.matches(&popup.target)
    }
}
