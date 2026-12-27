use serde::Deserialize;
use url::Url;
use webview2_com::WebMessageReceivedEventHandler;
use windows::core::Result;

use super::{
    native::Native,
    signal::{self, Signal, Signals},
    token::Token,
};

const SCRIPT: &str = include_str!("link.js");
const WEB_SCHEMES: [&str; 2] = ["http", "https"];

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Message {
    Link {
        url: String,
        shift: bool,
        middle: bool,
    },
}

fn clicked(json: &str) -> Option<Signal> {
    let Message::Link { url, shift, middle } = serde_json::from_str(json).ok()?;
    Some(Signal::Link(
        Url::parse(&url).ok().filter(web)?,
        shift,
        middle,
    ))
}

pub fn web(url: &Url) -> bool {
    WEB_SCHEMES.contains(&url.scheme())
}

pub fn wire(native: &Native, token: Token, signals: Signals) -> Result<()> {
    native.install(&token.script(SCRIPT))?;
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let Some(event) = token.open(&args).and_then(|json| clicked(&json)) else {
            return Ok(());
        };
        let source = signal::address(|value| unsafe { args.Source(value) })?;
        if source.as_ref().is_some_and(web) {
            signals.send(event);
        }
        Ok(())
    }));
    unsafe { native.webview.add_WebMessageReceived(&handler, &mut 0) }
}
