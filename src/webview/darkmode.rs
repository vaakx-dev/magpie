use serde::Deserialize;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, WebMessageReceivedEventHandler};
use windows::core::{HSTRING, Result};

use super::{
    native::Native,
    script::Slot,
    signal::{Signal, Signals, address, text},
};
use crate::{backdrop::Backdrop, darkmode::Config};

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Message {
    Backdrop(Backdrop),
}

#[derive(Default)]
pub struct DarkMode {
    script: Slot,
    applied: Option<Config>,
}

impl DarkMode {
    pub fn apply(&mut self, native: &Native, config: &Config) -> Result<()> {
        if self.applied.as_ref() == Some(config) {
            return Ok(());
        }
        self.applied = Some(config.clone());
        unsafe {
            native
                .webview
                .PostWebMessageAsJson(&HSTRING::from(config.message()))
        }?;
        native.fill(&self.script, &config.script())
    }
}

fn measured(args: &ICoreWebView2WebMessageReceivedEventArgs) -> Result<Option<Signal>> {
    let Some(page) = address(|value| unsafe { args.Source(value) })? else {
        return Ok(None);
    };
    let json = text(|value| unsafe { args.WebMessageAsJson(value) })?;
    let message = serde_json::from_str::<Message>(&json).ok();
    Ok(message.map(|Message::Backdrop(backdrop)| Signal::Backdrop { page, backdrop }))
}

pub fn wire(webview: &ICoreWebView2, signals: Signals) -> Result<()> {
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        if let Some(signal) = measured(&args)? {
            signals.send(signal);
        }
        Ok(())
    }));
    unsafe { webview.add_WebMessageReceived(&handler, &mut 0) }
}
