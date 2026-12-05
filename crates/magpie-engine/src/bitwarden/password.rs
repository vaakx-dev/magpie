use std::{ops::RangeInclusive, sync::LazyLock};

use zeroize::Zeroizing;

use super::error::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Password,
    Passphrase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    Uppercase,
    Lowercase,
    Numbers,
    Symbols,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub mode: Mode,
    length: usize,
    words: usize,
    classes: Vec<Class>,
}

pub const LENGTHS: RangeInclusive<usize> = 8..=64;
pub const WORD_COUNTS: RangeInclusive<usize> = 3..=10;
pub const SEPARATOR: char = '-';
const DEFAULT_LENGTH: usize = 20;
const DEFAULT_WORDS: usize = 4;

static WORDS: LazyLock<Vec<&str>> = LazyLock::new(|| include_str!("words.txt").lines().collect());

impl Class {
    pub const ALL: [Class; 4] = [
        Class::Uppercase,
        Class::Lowercase,
        Class::Numbers,
        Class::Symbols,
    ];

    pub fn alphabet(self) -> &'static str {
        match self {
            Class::Uppercase => "ABCDEFGHJKLMNPQRSTUVWXYZ",
            Class::Lowercase => "abcdefghijkmnopqrstuvwxyz",
            Class::Numbers => "23456789",
            Class::Symbols => "!@#$%^&*-_=+",
        }
    }
}

fn below(limit: usize) -> Result<usize, Error> {
    let limit = limit as u64;
    let unbiased_limit = u64::MAX - u64::MAX % limit;
    loop {
        let value = getrandom::u64().map_err(Error::Random)?;
        if value < unbiased_limit {
            return Ok((value % limit) as usize);
        }
    }
}

fn pick<T: Copy>(items: &[T]) -> Result<T, Error> {
    Ok(items[below(items.len())?])
}

fn push_capitalized(text: &mut String, word: &str) {
    let mut characters = word.chars();
    text.extend(characters.next().map(|first| first.to_ascii_uppercase()));
    text.push_str(characters.as_str());
}

impl Default for Recipe {
    fn default() -> Self {
        Self {
            mode: Mode::Password,
            length: DEFAULT_LENGTH,
            words: DEFAULT_WORDS,
            classes: Class::ALL.to_vec(),
        }
    }
}

impl Recipe {
    pub fn length(&self) -> usize {
        self.length
    }

    pub fn words(&self) -> usize {
        self.words
    }

    pub fn includes(&self, class: Class) -> bool {
        self.classes.contains(&class)
    }

    pub fn set_length(&mut self, length: usize) {
        self.length = length.clamp(*LENGTHS.start(), *LENGTHS.end());
    }

    pub fn set_words(&mut self, words: usize) {
        self.words = words.clamp(*WORD_COUNTS.start(), *WORD_COUNTS.end());
    }

    pub fn toggle(&mut self, class: Class) {
        match (self.includes(class), self.classes.len()) {
            (false, _) => {
                self.classes.push(class);
                self.classes.sort();
            }
            (true, 1) => {}
            (true, _) => self.classes.retain(|included| *included != class),
        }
    }

    pub fn generate(&self) -> Result<Zeroizing<String>, Error> {
        match self.mode {
            Mode::Password => self.password(),
            Mode::Passphrase => self.passphrase(),
        }
    }

    fn complete(&self, password: &str) -> bool {
        self.classes.iter().all(|class| {
            password
                .chars()
                .any(|character| class.alphabet().contains(character))
        })
    }

    fn random_text(&self, alphabet: &[char]) -> Result<Zeroizing<String>, Error> {
        let mut text = Zeroizing::new(String::with_capacity(self.length));
        for _ in 0..self.length {
            text.push(pick(alphabet)?);
        }
        Ok(text)
    }

    fn password(&self) -> Result<Zeroizing<String>, Error> {
        let alphabet: Vec<char> = self
            .classes
            .iter()
            .flat_map(|class| class.alphabet().chars())
            .collect();
        loop {
            let candidate = self.random_text(&alphabet)?;
            if self.complete(&candidate) {
                return Ok(candidate);
            }
        }
    }

    fn passphrase(&self) -> Result<Zeroizing<String>, Error> {
        let mut text = Zeroizing::new(String::new());
        for index in 0..self.words {
            if index > 0 {
                text.push(SEPARATOR);
            }
            push_capitalized(&mut text, pick(&WORDS)?);
        }
        if self.includes(Class::Numbers) {
            let digits: Vec<char> = Class::Numbers.alphabet().chars().collect();
            text.push(pick(&digits)?);
        }
        Ok(text)
    }
}
