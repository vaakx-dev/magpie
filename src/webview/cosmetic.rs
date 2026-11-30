use std::{collections::HashSet, mem, sync::Arc};

use serde::{Deserialize, Serialize};
use url::Url;
use webview2_com::{
    Microsoft::Web::WebView2::Win32::*, NavigationStartingEventHandler,
    WebMessageReceivedEventHandler,
};
use windows::core::{HSTRING, Result};

use super::{
    native::Native,
    script::Slot,
    signal::{address, text},
};
use magpie_engine::blocker::{PageCosmetics, ProceduralOrActionFilter, Shield, stylesheet};

const SCRIPT: &str = include_str!("cosmetic.js");
const PAGE_HOOK: &str = "magpie.cosmeticPage";

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Message {
    Page,
    Names {
        classes: HashSet<String>,
        ids: HashSet<String>,
    },
}

#[derive(Serialize)]
#[serde(tag = "kind")]
enum Reply {
    #[serde(rename = "cosmetic:page")]
    Page {
        css: String,
        procedural: Vec<ProceduralOrActionFilter>,
        generichide: bool,
    },
    #[serde(rename = "cosmetic:css")]
    Css { css: String },
}

fn json<T: Serialize + ?Sized>(value: &T) -> String {
    serde_json::to_string(value).expect("cosmetic data serializes")
}

fn post(webview: &ICoreWebView2, reply: &Reply) -> Result<()> {
    unsafe { webview.PostWebMessageAsJson(&HSTRING::from(json(reply))) }
}

fn page_reply(cosmetics: PageCosmetics) -> Reply {
    Reply::Page {
        css: cosmetics.css,
        procedural: cosmetics.procedural,
        generichide: cosmetics.generichide,
    }
}

fn document_start(shield: &Shield, page: &Url) -> String {
    let mut cosmetics = shield.page_cosmetics(page);
    let scriptlets = mem::take(&mut cosmetics.script);
    let host = json(page.host_str().unwrap_or_default());
    let reply = json(&page_reply(cosmetics));
    format!(
        "if (window === window.top && location.hostname === {host}) {{\n\
         window[Symbol.for(\"{PAGE_HOOK}\")]?.({reply});\n{scriptlets}\n}}"
    )
}

fn answer_page(shield: &Shield, webview: &ICoreWebView2, page: &Url) -> Result<()> {
    let cosmetics = shield.page_cosmetics(page);
    if !cosmetics.script.is_empty() {
        unsafe { webview.ExecuteScript(&HSTRING::from(&cosmetics.script), None) }?;
    }
    if cosmetics.css.is_empty() && cosmetics.procedural.is_empty() && !cosmetics.generichide {
        return Ok(());
    }
    post(webview, &page_reply(cosmetics))
}

fn answer_names(
    shield: &Shield,
    webview: &ICoreWebView2,
    page: &Url,
    classes: HashSet<String>,
    ids: HashSet<String>,
) -> Result<()> {
    let hidden = shield.class_id_selectors(page, &classes, &ids);
    if hidden.is_empty() {
        return Ok(());
    }
    post(
        webview,
        &Reply::Css {
            css: stylesheet(&hidden),
        },
    )
}

fn answer(
    shield: &Shield,
    webview: &ICoreWebView2,
    args: &ICoreWebView2WebMessageReceivedEventArgs,
) -> Result<()> {
    let Some(page) = address(|value| unsafe { args.Source(value) })? else {
        return Ok(());
    };
    let json = text(|value| unsafe { args.WebMessageAsJson(value) })?;
    let Ok(message) = serde_json::from_str::<Message>(&json) else {
        return Ok(());
    };
    match message {
        Message::Page => answer_page(shield, webview, &page),
        Message::Names { classes, ids } => answer_names(shield, webview, &page, classes, ids),
    }
}

fn prepare_each_page(webview: &ICoreWebView2, shield: Arc<Shield>) -> Result<()> {
    let slot = Slot::default();
    let handler = NavigationStartingEventHandler::create(Box::new(move |sender, args| {
        let (Some(sender), Some(args)) = (sender, args) else {
            return Ok(());
        };
        match address(|value| unsafe { args.Uri(value) })? {
            Some(page) => slot
                .replace(&sender, &document_start(&shield, &page))
                .map(drop),
            None => Ok(()),
        }
    }));
    unsafe { webview.add_NavigationStarting(&handler, &mut 0) }
}

fn answer_requests(webview: &ICoreWebView2, shield: Arc<Shield>) -> Result<()> {
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |sender, args| {
        match (sender, args) {
            (Some(sender), Some(args)) => answer(&shield, &sender, &args),
            _ => Ok(()),
        }
    }));
    unsafe { webview.add_WebMessageReceived(&handler, &mut 0) }
}

pub fn wire(native: &Native, shield: Arc<Shield>) -> Result<()> {
    native.install(SCRIPT)?;
    prepare_each_page(&native.webview, Arc::clone(&shield))?;
    answer_requests(&native.webview, shield)
}
