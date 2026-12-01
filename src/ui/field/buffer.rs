use std::{mem, ops::Range};

use zeroize::{Zeroize, Zeroizing};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    WordLeft,
    WordRight,
    Home,
    End,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Word,
    Space,
    Symbol,
}

struct Snapshot {
    content: Zeroizing<String>,
    anchor: usize,
    head: usize,
}

pub struct Buffer {
    content: String,
    anchor: usize,
    head: usize,
    undone: Vec<Snapshot>,
    redone: Vec<Snapshot>,
    typed_to: Option<usize>,
}

fn class(character: char) -> Class {
    match character {
        character if character.is_alphanumeric() || character == '_' => Class::Word,
        character if character.is_whitespace() => Class::Space,
        _ => Class::Symbol,
    }
}

impl Buffer {
    pub fn new(content: &str) -> Self {
        Self {
            content: content.to_owned(),
            anchor: 0,
            head: content.len(),
            undone: Vec::new(),
            redone: Vec::new(),
            typed_to: None,
        }
    }

    pub fn text(&self) -> &str {
        &self.content
    }

    pub fn cursor(&self) -> usize {
        self.head
    }

    pub fn reversed(&self) -> bool {
        self.head < self.anchor
    }

    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    pub fn selected(&self) -> &str {
        &self.content[self.selection()]
    }

    pub fn move_to(&mut self, offset: usize) {
        self.anchor = offset;
        self.head = offset;
    }

    pub fn select_to(&mut self, offset: usize) {
        self.head = offset;
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.head = self.content.len();
    }

    pub fn select_word_at(&mut self, offset: usize) {
        let Some(word) = self.class_around(offset) else {
            return;
        };
        self.anchor = self.run_start(offset, word);
        self.head = self.run_end(offset, word);
    }

    pub fn move_by(&mut self, motion: Motion) {
        let selection = self.selection();
        let target = match (motion, selection.is_empty()) {
            (Motion::Left, false) => selection.start,
            (Motion::Right, false) => selection.end,
            _ => self.target(motion),
        };
        self.move_to(target);
    }

    pub fn select_by(&mut self, motion: Motion) {
        self.select_to(self.target(motion));
    }

    pub fn replace(&mut self, range: Range<usize>, text: &str) {
        if range.is_empty() && text.is_empty() {
            return;
        }
        let typing = range.is_empty() && !text.is_empty();
        let continues_typing = typing && self.typed_to == Some(range.start);
        if !continues_typing {
            self.remember();
        }
        self.content.replace_range(range.clone(), text);
        let end = range.start + text.len();
        self.move_to(end);
        self.typed_to = typing.then_some(end);
    }

    pub fn take(&mut self) -> Zeroizing<String> {
        self.move_to(0);
        self.undone.clear();
        self.redone.clear();
        self.typed_to = None;
        Zeroizing::new(mem::take(&mut self.content))
    }

    pub fn undo(&mut self) {
        if let Some(earlier) = self.undone.pop() {
            let current = self.restore(earlier);
            self.redone.push(current);
        }
    }

    pub fn redo(&mut self) {
        if let Some(later) = self.redone.pop() {
            let current = self.restore(later);
            self.undone.push(current);
        }
    }

    pub fn insert(&mut self, text: &str) {
        self.replace(self.selection(), text);
    }

    pub fn erase(&mut self, motion: Motion) {
        let selection = self.selection();
        let target = self.target(motion);
        let range = match selection.is_empty() {
            true => target.min(self.head)..target.max(self.head),
            false => selection,
        };
        self.replace(range, "");
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            content: Zeroizing::new(self.content.clone()),
            anchor: self.anchor,
            head: self.head,
        }
    }

    fn remember(&mut self) {
        self.undone.push(self.snapshot());
        self.redone.clear();
    }

    fn restore(&mut self, snapshot: Snapshot) -> Snapshot {
        let current = self.snapshot();
        self.content.zeroize();
        self.content.push_str(&snapshot.content);
        self.anchor = snapshot.anchor;
        self.head = snapshot.head;
        self.typed_to = None;
        current
    }

    fn class_around(&self, offset: usize) -> Option<Class> {
        let after = self.content[offset..].chars().next();
        let before = self.content[..offset].chars().next_back();
        after.or(before).map(class)
    }

    fn target(&self, motion: Motion) -> usize {
        match motion {
            Motion::Left => self.previous_boundary(self.head),
            Motion::Right => self.next_boundary(self.head),
            Motion::WordLeft => self.word_start(self.head),
            Motion::WordRight => self.word_end(self.head),
            Motion::Home => 0,
            Motion::End => self.content.len(),
        }
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content[..offset]
            .char_indices()
            .next_back()
            .map_or(0, |(index, _)| index)
    }

    fn run_start(&self, offset: usize, kind: Class) -> usize {
        self.content[..offset]
            .char_indices()
            .rev()
            .take_while(|(_, character)| class(*character) == kind)
            .last()
            .map_or(offset, |(index, _)| index)
    }

    fn run_end(&self, offset: usize, kind: Class) -> usize {
        self.content[offset..]
            .char_indices()
            .find(|(_, character)| class(*character) != kind)
            .map_or(self.content.len(), |(index, _)| offset + index)
    }

    fn word_start(&self, offset: usize) -> usize {
        let after_space = self.run_start(offset, Class::Space);
        match self.content[..after_space].chars().next_back() {
            Some(character) => self.run_start(after_space, class(character)),
            None => 0,
        }
    }

    fn word_end(&self, offset: usize) -> usize {
        let word_end = match self.content[offset..].chars().next() {
            Some(character) => self.run_end(offset, class(character)),
            None => offset,
        };
        self.run_end(word_end, Class::Space)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content[offset..]
            .chars()
            .next()
            .map_or(offset, |character| offset + character.len_utf8())
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        self.content.zeroize();
    }
}
