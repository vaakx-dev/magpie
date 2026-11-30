use std::{collections::HashSet, sync::Arc};

use serde::{Deserialize, Serialize};
use url::Url;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, WebMessageReceivedEventHandler};
use windows::core::{HSTRING, Result};

use super::{
    script,
    signal::{address, text},
};
use magpie_engine::blocker::{ProceduralOrActionFilter, Shield, stylesheet};

const SCRIPT: &str = include_str!("cosmetic.js");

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

fn post(webview: &ICoreWebView2, reply: &Reply) -> Result<()> {
    let json = serde_json::to_string(reply).expect("cosmetic reply serializes");
    unsafe { webview.PostWebMessageAsJson(&HSTRING::from(json)) }
}

fn answer_page(shield: &Shield, webview: &ICoreWebView2, page: &Url) -> Result<()> {
    let cosmetics = shield.page_cosmetics(page);
    if !cosmetics.script.is_empty() {
        unsafe { webview.ExecuteScript(&HSTRING::from(&cosmetics.script), None) }?;
    }
    if cosmetics.css.is_empty() && cosmetics.procedural.is_empty() && !cosmetics.generichide {
        return Ok(());
    }
    post(
        webview,
        &Reply::Page {
            css: cosmetics.css,
            procedural: cosmetics.procedural,
            generichide: cosmetics.generichide,
        },
    )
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

pub fn wire(webview: &ICoreWebView2, shield: Arc<Shield>) -> Result<()> {
    script::install(webview, SCRIPT)?;
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |sender, args| {
        match (sender, args) {
            (Some(sender), Some(args)) => answer(&shield, &sender, &args),
            _ => Ok(()),
        }
    }));
    unsafe { webview.add_WebMessageReceived(&handler, &mut 0) }
}
