use regex::{Regex, RegexBuilder};

use super::address::Address;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Case {
    Insensitive,
    Sensitive,
}

#[derive(Clone, Copy)]
enum Start {
    Anywhere,
    Url,
    Host,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Open,
    Url,
}

pub(super) struct Glob {
    start: Start,
    body: String,
    end: End,
    case: Case,
}

pub(super) enum Pattern {
    Glob(Glob),
    Regex(Regex),
}

const HOST_ANCHOR: &str = "||";
const ANCHOR: char = '|';
const REGEX_DELIMITER: char = '/';
const WILDCARD: u8 = b'*';
const SEPARATOR: u8 = b'^';
const WORD_PUNCTUATION: &[u8] = b"_-.%";

fn separator(byte: u8) -> bool {
    !byte.is_ascii_alphanumeric() && !WORD_PUNCTUATION.contains(&byte)
}

fn fits(pattern: &[u8], text: &[u8], end: End) -> bool {
    match (pattern.split_first(), text.split_first()) {
        (None, _) => end == End::Open || text.is_empty(),
        (Some((&WILDCARD, rest)), _) => (0..=text.len()).any(|skip| fits(rest, &text[skip..], end)),
        (Some((&SEPARATOR, rest)), None) => fits(rest, text, end),
        (Some((&SEPARATOR, rest)), Some((&byte, tail))) => separator(byte) && fits(rest, tail, end),
        (Some((expected, rest)), Some((byte, tail))) => expected == byte && fits(rest, tail, end),
        (Some(_), None) => false,
    }
}

fn regex_source(text: &str) -> Option<&str> {
    text.strip_prefix(REGEX_DELIMITER)?
        .strip_suffix(REGEX_DELIMITER)
        .filter(|source| !source.is_empty())
}

fn regex(source: &str, case: Case) -> Option<Regex> {
    RegexBuilder::new(source)
        .case_insensitive(case == Case::Insensitive)
        .build()
        .ok()
}

fn anchored(text: &str) -> (Start, &str) {
    if let Some(rest) = text.strip_prefix(HOST_ANCHOR) {
        return (Start::Host, rest);
    }
    match text.strip_prefix(ANCHOR) {
        Some(rest) => (Start::Url, rest),
        None => (Start::Anywhere, text),
    }
}

fn ended(text: &str) -> (&str, End) {
    match text.strip_suffix(ANCHOR) {
        Some(body) => (body, End::Url),
        None => (text, End::Open),
    }
}

impl Glob {
    fn parse(text: &str, case: Case) -> Self {
        let (start, rest) = anchored(text);
        let (body, end) = ended(rest);
        let body = match case {
            Case::Insensitive => body.to_ascii_lowercase(),
            Case::Sensitive => body.to_owned(),
        };
        Self {
            start,
            body,
            end,
            case,
        }
    }

    fn matches(&self, address: &Address) -> bool {
        let text = match self.case {
            Case::Insensitive => address.lower.as_bytes(),
            Case::Sensitive => address.url.as_bytes(),
        };
        let fits_at = |at: usize| fits(self.body.as_bytes(), &text[at..], self.end);
        match self.start {
            Start::Url => fits_at(0),
            Start::Host => address.host_starts().any(fits_at),
            Start::Anywhere => (0..=text.len()).any(fits_at),
        }
    }
}

impl Pattern {
    pub fn parse(text: &str, case: Case) -> Option<Self> {
        match regex_source(text) {
            Some(source) => regex(source, case).map(Self::Regex),
            None => Some(Self::Glob(Glob::parse(text, case))),
        }
    }

    pub fn matches(&self, address: &Address) -> bool {
        match self {
            Self::Glob(glob) => glob.matches(address),
            Self::Regex(regex) => regex.is_match(&address.url),
        }
    }
}
