use std::{collections::HashSet, mem, sync::Arc};

use serde::{Deserialize, Serialize};
use url::Url;
use webview2_com::{
    FrameChildFrameCreatedEventHandler, FrameCreatedEventHandler,
    FrameWebMessageReceivedEventHandler, Microsoft::Web::WebView2::Win32::*,
    NavigationStartingEventHandler, WebMessageReceivedEventHandler,
};
use windows::core::{HSTRING, Interface, Result};

use super::{
    native::Native,
    script::Slot,
    signal::{CurrentPage, address, text},
};
use magpie_engine::blocker::{
    Frame, HIDER_SCRIPT, PageCosmetics, ProceduralOrActionFilter, Shield, stylesheet,
};

const SCRIPT: &str = include_str!("cosmetic.js");
const PAGE_HOOK: &str = "magpie.cosmeticPage";

#[derive(Deserialize)]
struct Names {
    classes: HashSet<String>,
    ids: HashSet<String>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Message {
    Page,
    Names(Names),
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
    #[serde(rename = "cosmetic:collapse")]
    Collapse { url: String },
}

enum Target {
    Page(ICoreWebView2),
    Frame(ICoreWebView2Frame2),
}

#[derive(Clone)]
struct Frames {
    shield: Arc<Shield>,
    page: CurrentPage,
}

fn json<T: Serialize + ?Sized>(value: &T) -> String {
    serde_json::to_string(value).expect("cosmetic data serializes")
}

impl Target {
    fn post(&self, reply: &Reply) -> Result<()> {
        let message = HSTRING::from(json(reply));
        match self {
            Target::Page(webview) => unsafe { webview.PostWebMessageAsJson(&message) },
            Target::Frame(frame) => unsafe { frame.PostWebMessageAsJson(&message) },
        }
    }

    fn run(&self, script: &str) -> Result<()> {
        let script = HSTRING::from(script);
        match self {
            Target::Page(webview) => unsafe { webview.ExecuteScript(&script, None) },
            Target::Frame(frame) => unsafe { frame.ExecuteScript(&script, None) },
        }
    }
}

fn page_reply(cosmetics: PageCosmetics) -> Reply {
    Reply::Page {
        css: cosmetics.css,
        procedural: cosmetics.procedural,
        generichide: cosmetics.generichide,
    }
}

fn document_start(shield: &Shield, page: &Url) -> String {
    let mut cosmetics = shield.page_cosmetics(Frame::top(page));
    let scriptlets = mem::take(&mut cosmetics.script);
    let origin = json(&page.origin().ascii_serialization());
    let reply = json(&page_reply(cosmetics));
    format!(
        "if (window === window.top && location.origin === {origin}) {{\n\
         window[Symbol.for(\"{PAGE_HOOK}\")]?.({reply});\n{scriptlets}\n}}"
    )
}

fn answer_page(shield: &Shield, target: &Target, frame: Frame) -> Result<()> {
    let cosmetics = shield.page_cosmetics(frame);
    if !cosmetics.script.is_empty() {
        target.run(&cosmetics.script)?;
    }
    if cosmetics.css.is_empty() && cosmetics.procedural.is_empty() && !cosmetics.generichide {
        return Ok(());
    }
    target.post(&page_reply(cosmetics))
}

fn answer_names(shield: &Shield, target: &Target, frame: Frame, names: Names) -> Result<()> {
    let hidden = shield.class_id_selectors(frame, &names.classes, &names.ids);
    if hidden.is_empty() {
        return Ok(());
    }
    target.post(&Reply::Css {
        css: stylesheet(&hidden),
    })
}

fn answer(shield: &Shield, target: &Target, frame: Frame, message: Message) -> Result<()> {
    match message {
        Message::Page => answer_page(shield, target, frame),
        Message::Names(names) => answer_names(shield, target, frame, names),
    }
}

fn received(args: &ICoreWebView2WebMessageReceivedEventArgs) -> Result<Option<(Url, Message)>> {
    let Some(source) = address(|value| unsafe { args.Source(value) })? else {
        return Ok(None);
    };
    let json = text(|value| unsafe { args.WebMessageAsJson(value) })?;
    Ok(serde_json::from_str(&json)
        .ok()
        .map(|message| (source, message)))
}

impl Frames {
    fn answer(
        &self,
        sender: &ICoreWebView2Frame,
        args: &ICoreWebView2WebMessageReceivedEventArgs,
    ) -> Result<()> {
        let Some((source, message)) = received(args)? else {
            return Ok(());
        };
        let Some(page) = self.page.borrow().clone() else {
            return Ok(());
        };
        let frame = Frame {
            url: &source,
            page: &page,
        };
        answer(&self.shield, &Target::Frame(sender.cast()?), frame, message)
    }

    fn answer_requests(&self, frame: &ICoreWebView2Frame) -> Result<()> {
        let frames = self.clone();
        let handler = FrameWebMessageReceivedEventHandler::create(Box::new(move |sender, args| {
            match (sender, args) {
                (Some(sender), Some(args)) => frames.answer(&sender, &args),
                _ => Ok(()),
            }
        }));
        unsafe {
            frame
                .cast::<ICoreWebView2Frame2>()?
                .add_WebMessageReceived(&handler, &mut 0)
        }
    }

    fn watch_children(&self, frame: &ICoreWebView2Frame) -> Result<()> {
        let frames = self.clone();
        let handler =
            FrameChildFrameCreatedEventHandler::create(Box::new(move |_, args| frames.adopt(args)));
        unsafe {
            frame
                .cast::<ICoreWebView2Frame7>()?
                .add_FrameCreated(&handler, &mut 0)
        }
    }

    fn adopt(&self, created: Option<ICoreWebView2FrameCreatedEventArgs>) -> Result<()> {
        let Some(created) = created else {
            return Ok(());
        };
        let frame = unsafe { created.Frame() }?;
        self.answer_requests(&frame)?;
        self.watch_children(&frame)
    }
}

fn prepare_each_page(webview: &ICoreWebView2, shield: Arc<Shield>) -> Result<()> {
    let slot = Slot::default();
    let handler = NavigationStartingEventHandler::create(Box::new(move |sender, args| {
        let (Some(sender), Some(args)) = (sender, args) else {
            return Ok(());
        };
        match address(|value| unsafe { args.Uri(value) })? {
            Some(page) => slot
                .replace(&sender, &document_start(&shield, &page))
                .map(drop),
            None => Ok(()),
        }
    }));
    unsafe { webview.add_NavigationStarting(&handler, &mut 0) }
}

fn answer_requests(webview: &ICoreWebView2, shield: Arc<Shield>) -> Result<()> {
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |sender, args| {
        let (Some(sender), Some(args)) = (sender, args) else {
            return Ok(());
        };
        let Some((page, message)) = received(&args)? else {
            return Ok(());
        };
        answer(&shield, &Target::Page(sender), Frame::top(&page), message)
    }));
    unsafe { webview.add_WebMessageReceived(&handler, &mut 0) }
}

fn answer_frames(webview: &ICoreWebView2, frames: Frames) -> Result<()> {
    let handler = FrameCreatedEventHandler::create(Box::new(move |_, args| frames.adopt(args)));
    unsafe {
        webview
            .cast::<ICoreWebView2_4>()?
            .add_FrameCreated(&handler, &mut 0)
    }
}

pub fn refresh(native: &Native, shield: &Shield) {
    let Some(page) = native
        .source()
        .filter(|url| matches!(url.scheme(), "http" | "https"))
    else {
        return;
    };
    native.post(&json(&page_reply(shield.page_cosmetics(Frame::top(&page)))));
}

pub fn collapse(webview: &ICoreWebView2, blocked: &Url) -> Result<()> {
    Target::Page(webview.clone()).post(&Reply::Collapse {
        url: blocked.to_string(),
    })
}

pub fn wire(native: &Native, shield: Arc<Shield>, page: CurrentPage) -> Result<()> {
    native.install(&format!(
        "(() => {{
{HIDER_SCRIPT}
{SCRIPT}
}})();"
    ))?;
    prepare_each_page(&native.webview, Arc::clone(&shield))?;
    answer_requests(&native.webview, Arc::clone(&shield))?;
    answer_frames(&native.webview, Frames { shield, page })
}

#[cfg(test)]
mod tests {
    use super::*;
    use magpie_engine::blocker::Preset;

    #[test]
    fn aggressive_document_start_adds_only_css_to_the_origin_reply() {
        let page = Url::parse("https://news.example:8443/article").unwrap();
        let shield = Shield::new(Vec::<String>::new());
        let baseline = document_start(&shield, &page);
        shield.set_override(&page, Some(Preset::Aggressive.protection()));
        let injection = document_start(&shield, &page);
        let (prefix, rest) = injection.split_once("?.(").unwrap();
        let (reply, suffix) = rest
            .split_once(
                ");
",
            )
            .unwrap();
        let mut message: serde_json::Value = serde_json::from_str(reply).unwrap();
        let css = message["css"].as_str().unwrap();
        assert!(css.contains("#onetrust-banner-sdk{display:none !important}"));
        assert!(css.contains(".newsletter-popup{display:none !important}"));
        assert!(
            css.lines()
                .all(|rule| rule.ends_with("{display:none !important}"))
        );
        message["css"] = serde_json::json!("");
        assert_eq!(
            format!(
                "{prefix}?.({message});
{suffix}"
            ),
            baseline
        );
        shield.set_override(&page, None);
        assert_eq!(document_start(&shield, &page), baseline);
    }
}
