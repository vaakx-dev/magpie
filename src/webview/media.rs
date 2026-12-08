use serde::{Deserialize, Serialize};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, WebMessageReceivedEventHandler};
use windows::core::{HSTRING, Result};

use super::{
    native::{Native, report},
    signal::{Signal, Signals},
    token::Token,
};

const SCRIPT: &str = include_str!("media.js");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Playback {
    Playing,
    Paused,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub state: Playback,
    #[serde(default)]
    pub position: Option<f64>,
    #[serde(default)]
    pub duration: Option<f64>,
    #[serde(default)]
    pub artwork: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Control {
    Toggle,
    Next,
    Previous,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Message {
    Media(Track),
}

#[derive(Serialize)]
struct Command {
    control: Control,
}

#[derive(Serialize)]
struct SeekCommand {
    control: &'static str,
    position: f64,
}

pub fn track(json: &str) -> Option<Track> {
    match serde_json::from_str(json) {
        Ok(Message::Media(track)) => Some(track),
        Err(_) => None,
    }
}

pub(super) fn wire(native: &Native, token: Token, signals: Signals) -> Result<()> {
    native.install(&token.script(SCRIPT))?;
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        let played = args
            .and_then(|args| token.open(&args))
            .and_then(|json| track(&json));
        if let Some(track) = played {
            signals.send(Signal::Track(track));
        }
        Ok(())
    }));
    unsafe { native.webview.add_WebMessageReceived(&handler, &mut 0) }
}

pub fn control(webview: &ICoreWebView2, control: Control) {
    let json = serde_json::to_string(&Command { control })
        .expect("a media command always serializes to JSON");
    report(unsafe { webview.PostWebMessageAsJson(&HSTRING::from(json)) });
}

pub fn seek(webview: &ICoreWebView2, position: f64) {
    let json = serde_json::to_string(&SeekCommand {
        control: "seek",
        position: position.max(0.0),
    })
    .expect("a media seek command always serializes to JSON");
    report(unsafe { webview.PostWebMessageAsJson(&HSTRING::from(json)) });
}
