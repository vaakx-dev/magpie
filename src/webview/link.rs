use serde::Deserialize;
use url::Url;
use webview2_com::WebMessageReceivedEventHandler;
use windows::core::Result;

use super::{
    Disposition,
    native::Native,
    signal::{Signal, Signals},
    token::Token,
};

const SCRIPT: &str = include_str!("link.js");
const WEB_SCHEMES: [&str; 2] = ["http", "https"];

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Message {
    Background { url: String },
}

fn background(json: &str) -> Option<Url> {
    let Message::Background { url } = serde_json::from_str(json).ok()?;
    Url::parse(&url).ok().filter(web)
}

pub fn web(url: &Url) -> bool {
    WEB_SCHEMES.contains(&url.scheme())
}

pub fn wire(native: &Native, token: Token, signals: Signals) -> Result<()> {
    native.install(&token.script(SCRIPT))?;
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        let opened = args
            .and_then(|args| token.open(&args))
            .and_then(|json| background(&json));
        if let Some(url) = opened {
            signals.send(Signal::Opened(url, Disposition::Background));
        }
        Ok(())
    }));
    unsafe { native.webview.add_WebMessageReceived(&handler, &mut 0) }
}
