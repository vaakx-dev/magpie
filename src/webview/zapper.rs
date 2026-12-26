use super::{
    WebView,
    native::Native,
    signal::{self, Signal, Signals},
    token::Token,
};
use crate::storage::{permissions::Origin, zapper::Edit};
use serde::Deserialize;
use webview2_com::WebMessageReceivedEventHandler;
use windows::core::Result;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Pick {
    Hide { selector: String, session: String },
    Undo { session: String },
    Done { session: String },
}

pub fn wire(native: &Native, token: Token, signals: Signals) -> Result<()> {
    native.install(&token.script(include_str!("zapper.js")))?;
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let Some(message) = token.open(&args) else {
            return Ok(());
        };
        if message.len() > 600 {
            return Ok(());
        }
        let (session, edit) = match serde_json::from_str(&message) {
            Ok(Pick::Hide { selector, session }) => (session, Some(Edit::Hide(selector))),
            Ok(Pick::Undo { session }) => (session, Some(Edit::Undo)),
            Ok(Pick::Done { session }) => (session, None),
            Err(_) => return Ok(()),
        };
        let Ok(session) = uuid::Uuid::parse_str(&session) else {
            return Ok(());
        };
        let source = signal::address(|value| unsafe { args.Source(value) })?;
        if let Some(origin) = source
            .as_ref()
            .filter(|url| super::link::web(url))
            .and_then(Origin::of)
        {
            signals.send(Signal::Zapper(origin, session, edit));
        }
        Ok(())
    }));
    unsafe { native.webview.add_WebMessageReceived(&handler, &mut 0) }
}

impl WebView {
    pub fn send_selectors(&self, origin: &Origin, rules: &[String], start: bool) {
        let Some(native) = self.native.as_ref() else {
            return;
        };
        let source = native.source();
        if source
            .as_ref()
            .filter(|url| super::link::web(url))
            .and_then(Origin::of)
            .as_ref()
            != Some(origin)
        {
            return;
        }
        let session = start.then(|| {
            let session = uuid::Uuid::new_v4();
            self.picker.set(Some(session));
            session.to_string()
        });
        native.post(&serde_json::json!({"kind":"magpie-zapper","origin":origin.as_str(),"rules":rules,"session":session}).to_string());
    }
}
