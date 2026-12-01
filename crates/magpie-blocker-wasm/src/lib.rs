use std::{cell::RefCell, collections::HashSet};

use adblock::Engine;
use magpie_shield::{
    Decision, attach_resources, baseline_engine, check, class_id_css as names_css,
    page_cosmetics as cosmetics_for,
};
use serde::Deserialize;

const FIELD_SEPARATOR: char = '\n';
const BLOCK_PREFIX: &str = "B";
const REDIRECT_PREFIX: &str = "R";

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::new(baseline_engine());
    static EXCHANGE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[derive(Deserialize)]
struct NamesRequest {
    page: String,
    classes: HashSet<String>,
    ids: HashSet<String>,
}

fn received(bytes: &[u8], length: usize) -> Option<&str> {
    str::from_utf8(bytes.get(..length)?).ok()
}

fn reply(bytes: Vec<u8>) -> usize {
    let length = bytes.len();
    EXCHANGE.set(bytes);
    length
}

fn decision_bytes(fields: &str) -> Vec<u8> {
    let mut fields = fields.split(FIELD_SEPARATOR);
    let (Some(url), Some(source), Some(kind), Some(method)) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Vec::new();
    };
    let decision = ENGINE.with_borrow(|engine| check(engine, url, source, kind, method));
    match decision {
        Decision::Allow => Vec::new(),
        Decision::Block => BLOCK_PREFIX.as_bytes().to_vec(),
        Decision::Redirect(uri) => format!("{REDIRECT_PREFIX}{uri}").into_bytes(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn exchange(length: usize) -> *mut u8 {
    EXCHANGE.with_borrow_mut(|bytes| {
        bytes.resize(length, 0);
        bytes.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn load_snapshot(length: usize) -> bool {
    let snapshot = EXCHANGE.take();
    let Some(serialized) = snapshot.get(..length) else {
        return false;
    };
    let mut fresh = Engine::default();
    attach_resources(&mut fresh);
    if fresh.deserialize(serialized).is_err() {
        return false;
    }
    ENGINE.set(fresh);
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn check_request(length: usize) -> usize {
    let response = EXCHANGE.with_borrow(|bytes| {
        received(bytes, length)
            .map(decision_bytes)
            .unwrap_or_default()
    });
    reply(response)
}

#[unsafe(no_mangle)]
pub extern "C" fn page_cosmetics(length: usize) -> usize {
    let payload = EXCHANGE.with_borrow(|bytes| {
        received(bytes, length)
            .and_then(|page| {
                let cosmetics = ENGINE.with_borrow(|engine| cosmetics_for(engine, page));
                serde_json::to_vec(&cosmetics).ok()
            })
            .unwrap_or_default()
    });
    reply(payload)
}

#[unsafe(no_mangle)]
pub extern "C" fn class_id_css(length: usize) -> usize {
    let css = EXCHANGE.with_borrow(|bytes| {
        bytes
            .get(..length)
            .and_then(|request| serde_json::from_slice::<NamesRequest>(request).ok())
            .map(|request| {
                ENGINE.with_borrow(|engine| {
                    names_css(engine, &request.page, &request.classes, &request.ids)
                })
            })
            .unwrap_or_default()
    });
    reply(css.into_bytes())
}
