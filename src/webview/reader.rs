use webview2_com::WebMessageReceivedEventHandler;
use windows::core::Result;

use super::{
    native::Native,
    signal::{Signal, Signals},
    token::Token,
};
use crate::{
    locale::Locale,
    reader::{Config, SCRIPT},
};

pub fn wire(native: &Native, token: Token, signals: Signals) -> Result<()> {
    native.install(&token.script(SCRIPT))?;
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        let styled = args
            .and_then(|args| token.open(&args))
            .and_then(|json| Config::parse(&json));
        if let Some(config) = styled {
            signals.send(Signal::Reader(config));
        }
        Ok(())
    }));
    unsafe { native.webview.add_WebMessageReceived(&handler, &mut 0) }
}

pub fn toggle(native: &Native, config: &Config, locale: Locale) {
    native.post(&config.opening(locale));
}
