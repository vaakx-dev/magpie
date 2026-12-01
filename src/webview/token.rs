use serde::Deserialize;
use uuid::Uuid;
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2WebMessageReceivedEventArgs;
use zeroize::Zeroizing;

use super::signal::text;

const SEND: &str = include_str!("send.js");

#[derive(Clone)]
pub struct Token(String);

#[derive(Deserialize)]
struct Envelope {
    token: String,
    message: String,
}

impl Token {
    pub fn new() -> Self {
        Self(Uuid::new_v4().simple().to_string())
    }

    pub fn script(&self, source: &str) -> String {
        format!("({source})({SEND}(\"{}\"));", self.0)
    }

    pub fn open(
        &self,
        args: &ICoreWebView2WebMessageReceivedEventArgs,
    ) -> Option<Zeroizing<String>> {
        let json = text(|value| unsafe { args.TryGetWebMessageAsString(value) }).ok()?;
        let envelope: Envelope = serde_json::from_str(&Zeroizing::new(json)).ok()?;
        let message = Zeroizing::new(envelope.message);
        (envelope.token == self.0).then_some(message)
    }
}
