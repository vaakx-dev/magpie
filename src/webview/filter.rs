use std::{cell::Cell, rc::Rc};

use url::Url;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, WebResourceRequestedEventHandler};
use windows::{
    Win32::{System::Com::IStream, UI::Shell::SHCreateMemStream},
    core::{BOOL, HSTRING, Interface, PCWSTR, Result, w},
};

use super::{
    cosmetic,
    runtime::Runtime,
    scheme,
    signal::{CurrentPage, address, text},
};
use crate::{config::Privacy, internal, locale::Locale};
use magpie_engine::{
    blocker::{Decision, DecodedDataUri, Resource, captcha, decode_data_uri},
    tracking::{Referrer, referrer},
};

const PRIVACY_HEADERS: [(PCWSTR, PCWSTR); 2] = [(w!("DNT"), w!("1")), (w!("Sec-GPC"), w!("1"))];
const ACCEPT_LANGUAGE: PCWSTR = w!("Accept-Language");
const REFERER: PCWSTR = w!("Referer");
const PURPOSE_HEADERS: [PCWSTR; 2] = [w!("Sec-Purpose"), w!("Purpose")];
const PREFETCH: &str = "prefetch";

enum Action {
    BlockResource,
    BlockElement,
    BlockSpeculation,
    Redirect(DecodedDataUri),
}

struct Response {
    status: i32,
    reason: PCWSTR,
    headers: PCWSTR,
}

pub struct Filter {
    pub environment: ICoreWebView2Environment,
    pub runtime: Rc<Runtime>,
    pub page: CurrentPage,
    pub blocked: Rc<Cell<usize>>,
}

impl Action {
    fn response(&self) -> Option<Response> {
        match self {
            Self::BlockResource | Self::BlockElement => Some(Response {
                status: 204,
                reason: w!("No Content"),
                headers: w!(""),
            }),
            Self::BlockSpeculation => Some(Response {
                status: 503,
                reason: w!("Service Unavailable"),
                headers: w!("Cache-Control: no-store"),
            }),
            Self::Redirect(_) => None,
        }
    }
}

fn resource(context: COREWEBVIEW2_WEB_RESOURCE_CONTEXT, url: &Url, page: &Url) -> Resource {
    match context {
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT if url == page => Resource::Document,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => Resource::Subdocument,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET => Resource::Stylesheet,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => Resource::Image,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => Resource::Media,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT => Resource::Font,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => Resource::Script,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST
        | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH => Resource::Fetch,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET => Resource::WebSocket,
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING => Resource::Ping,
        _ => Resource::Other,
    }
}

fn blocked(resource: Resource) -> Action {
    match resource {
        Resource::Image | Resource::Media | Resource::Subdocument => Action::BlockElement,
        _ => Action::BlockResource,
    }
}

fn announce(webview: &ICoreWebView2, url: &Url, action: &Action) -> Result<()> {
    match action {
        Action::BlockElement => cosmetic::collapse(webview, url),
        _ => Ok(()),
    }
}

fn header(headers: &ICoreWebView2HttpRequestHeaders, name: PCWSTR) -> Result<Option<String>> {
    let mut present = BOOL::default();
    unsafe { headers.Contains(name, &mut present) }?;
    if !present.as_bool() {
        return Ok(None);
    }
    text(|value| unsafe { headers.GetHeader(name, value) }).map(Some)
}

fn prefetching(purpose: &str) -> bool {
    purpose
        .split(';')
        .next()
        .is_some_and(|kind| kind.trim().eq_ignore_ascii_case(PREFETCH))
}

fn speculative(headers: &ICoreWebView2HttpRequestHeaders) -> Result<bool> {
    let purposes = PURPOSE_HEADERS
        .iter()
        .map(|name| header(headers, *name))
        .collect::<Result<Vec<_>>>()?;
    Ok(purposes
        .iter()
        .flatten()
        .any(|purpose| prefetching(purpose)))
}

fn send_privacy_signals(headers: &ICoreWebView2HttpRequestHeaders) -> Result<()> {
    PRIVACY_HEADERS
        .iter()
        .try_for_each(|(name, value)| unsafe { headers.SetHeader(*name, *value) })
}

fn send_language(headers: &ICoreWebView2HttpRequestHeaders, locale: Locale) -> Result<()> {
    let languages = HSTRING::from(locale.accept_language());
    unsafe { headers.SetHeader(ACCEPT_LANGUAGE, &languages) }
}

fn trim_referrer(headers: &ICoreWebView2HttpRequestHeaders, destination: &Url) -> Result<()> {
    let Some(source) = header(headers, REFERER)?.and_then(|value| Url::parse(&value).ok()) else {
        return Ok(());
    };
    match referrer(&source, destination) {
        Referrer::Keep => Ok(()),
        Referrer::Trim(origin) => unsafe { headers.SetHeader(REFERER, &HSTRING::from(origin)) },
        Referrer::Remove => unsafe { headers.RemoveHeader(REFERER) },
    }
}

fn context(
    args: &ICoreWebView2WebResourceRequestedEventArgs,
) -> Result<COREWEBVIEW2_WEB_RESOURCE_CONTEXT> {
    let mut context = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
    unsafe { args.ResourceContext(&mut context) }?;
    Ok(context)
}

impl Filter {
    fn decide(
        &self,
        args: &ICoreWebView2WebResourceRequestedEventArgs,
        headers: &ICoreWebView2HttpRequestHeaders,
        url: &Url,
        method: &str,
        privacy: Privacy,
    ) -> Result<Option<Action>> {
        if privacy.block_preloading.on() && speculative(headers)? {
            return Ok(Some(Action::BlockSpeculation));
        }
        let context = context(args)?;
        if privacy.block_pings.on()
            && context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING
            && !captcha::exempt(url.as_str())
        {
            return Ok(Some(Action::BlockResource));
        }
        let page = self.page.borrow();
        let Some(page) = page.as_ref() else {
            return Ok(None);
        };
        let resource = resource(context, url, page);
        let decision = self.runtime.shield().decide(url, page, resource, method);
        Ok(match decision {
            Decision::Allow => None,
            Decision::Block => Some(blocked(resource)),
            Decision::Redirect(uri) => Some(match decode_data_uri(&uri) {
                Some(decoded) => Action::Redirect(decoded),
                None => Action::BlockResource,
            }),
        })
    }

    fn respond(
        &self,
        args: &ICoreWebView2WebResourceRequestedEventArgs,
        action: &Action,
    ) -> Result<()> {
        if let Action::Redirect(decoded) = action {
            let headers = HSTRING::from(format!(
                "Content-Type: {}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-store",
                decoded.mime
            ));
            let body = unsafe { SHCreateMemStream(Some(&decoded.body)) };
            let response = unsafe {
                self.environment
                    .CreateWebResourceResponse(body.as_ref(), 200, w!("OK"), &headers)
            }?;
            return unsafe { args.SetResponse(&response) };
        }
        let Some(Response {
            status,
            reason,
            headers,
        }) = action.response()
        else {
            return Ok(());
        };
        let response = unsafe {
            self.environment
                .CreateWebResourceResponse(None::<&IStream>, status, reason, headers)
        }?;
        unsafe { args.SetResponse(&response) }
    }

    fn dress(
        &self,
        headers: &ICoreWebView2HttpRequestHeaders,
        url: &Url,
        privacy: Privacy,
    ) -> Result<()> {
        if privacy.do_not_track.on() {
            send_privacy_signals(headers)?;
        }
        if let Some(locale) = self.runtime.language().chosen() {
            send_language(headers, locale)?;
        }
        if privacy.trim_referrer.on() {
            trim_referrer(headers, url)?;
        }
        Ok(())
    }

    fn check(
        &self,
        webview: &ICoreWebView2,
        args: &ICoreWebView2WebResourceRequestedEventArgs,
    ) -> Result<()> {
        let request = unsafe { args.Request() }?;
        let Some(url) = address(|value| unsafe { request.Uri(value) })? else {
            return Ok(());
        };
        if url.scheme() == internal::SCHEME {
            return scheme::serve(&self.environment, args, &url);
        }
        let headers = unsafe { request.Headers() }?;
        let method = text(|value| unsafe { request.Method(value) })?;
        let privacy = self.runtime.privacy();
        match self.decide(args, &headers, &url, &method, privacy)? {
            Some(action) => {
                self.blocked.set(self.blocked.get().saturating_add(1));
                self.respond(args, &action)?;
                announce(webview, &url, &action)
            }
            None => self.dress(&headers, &url, privacy),
        }
    }
}

pub fn wire(webview: &ICoreWebView2, filter: Filter) -> Result<()> {
    let every_source = webview.cast::<ICoreWebView2_22>()?;
    unsafe {
        every_source.AddWebResourceRequestedFilterWithRequestSourceKinds(
            w!("*"),
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
        )
    }?;
    let handler = WebResourceRequestedEventHandler::create(Box::new(move |sender, args| {
        match (sender, args) {
            (Some(sender), Some(args)) => filter.check(&sender, &args),
            _ => Ok(()),
        }
    }));
    unsafe { webview.add_WebResourceRequested(&handler, &mut 0) }
}
