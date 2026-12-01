use serde::Deserialize;
use webview2_com::{
    Microsoft::Web::WebView2::Win32::*, WebMessageReceivedEventHandler,
    ZoomFactorChangedEventHandler,
};
use windows::core::Result;

use super::{
    native::{Native, report},
    signal::{Signal, Signals},
    token::Token,
};
use crate::zoom::Step;

const SCRIPT: &str = include_str!("zoom.js");

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Message {
    Zoom { step: Step },
}

pub(super) fn factor(controller: &ICoreWebView2Controller) -> Result<f64> {
    let mut factor = 0.0;
    unsafe { controller.ZoomFactor(&mut factor) }?;
    Ok(factor)
}

fn step(json: &str) -> Option<Step> {
    let Message::Zoom { step } = serde_json::from_str(json).ok()?;
    Some(step)
}

fn disable_native_zoom(webview: &ICoreWebView2) -> Result<()> {
    unsafe { webview.Settings()?.SetIsZoomControlEnabled(false) }
}

pub(super) fn set(controller: &ICoreWebView2Controller, wanted: f64) -> Result<()> {
    if factor(controller)? == wanted {
        return Ok(());
    }
    unsafe { controller.SetZoomFactor(wanted) }
}

fn on_wheel(native: &Native, token: Token, signals: Signals) -> Result<()> {
    native.install(&token.script(SCRIPT))?;
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        let stepped = args
            .and_then(|args| token.open(&args))
            .and_then(|json| step(&json));
        if let Some(step) = stepped {
            signals.send(Signal::Zoom(step));
        }
        Ok(())
    }));
    unsafe { native.webview.add_WebMessageReceived(&handler, &mut 0) }
}

fn on_drift(controller: &ICoreWebView2Controller, signals: Signals) -> Result<()> {
    let handler = ZoomFactorChangedEventHandler::create(Box::new(move |_, _| {
        signals.send(Signal::ZoomDrifted);
        Ok(())
    }));
    unsafe { controller.add_ZoomFactorChanged(&handler, &mut 0) }
}

pub fn wire(native: &Native, token: Token, signals: &Signals) -> Result<()> {
    disable_native_zoom(&native.webview)?;
    on_wheel(native, token, signals.clone())?;
    on_drift(&native.controller, signals.clone())
}

impl Native {
    pub fn zoom_to(&self, wanted: f64) {
        report(set(&self.controller, wanted));
    }
}
