use webview2_com::WebMessageReceivedEventHandler;
use windows::core::Result;

use super::{
    native::Native,
    signal::{Signal, Signals},
    token::Token,
};
use magpie_engine::sponsorblock::{Bridge, Request};

pub fn wire(native: &Native, token: Token, signals: Signals) -> Result<()> {
    native.install(&token.script(Bridge::WebView2.script()))?;
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        let requested = args
            .and_then(|args| token.open(&args))
            .and_then(|json| Request::parse(&json));
        if let Some(request) = requested {
            signals.send(Signal::SponsorBlock(request));
        }
        Ok(())
    }));
    unsafe { native.webview.add_WebMessageReceived(&handler, &mut 0) }
}
