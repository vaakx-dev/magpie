use url::{Host, Position, Url};

use crate::{config::Search, internal::Page};

pub enum Destination {
    Address(Url),
    Search(Url),
}

const OPENABLE_SCHEMES: [&str; 4] = ["http", "https", "data", "file"];
const LOCAL_DOMAIN: &str = "localhost";
const LOCAL_DOMAIN_SUFFIX: &str = ".localhost";

fn local(host: Host<&str>) -> bool {
    match host {
        Host::Domain(domain) => domain == LOCAL_DOMAIN || domain.ends_with(LOCAL_DOMAIN_SUFFIX),
        Host::Ipv4(ip) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        Host::Ipv6(ip) => ip.is_loopback(),
    }
}

fn host_like(input: &str) -> Option<Url> {
    if input.contains(char::is_whitespace) {
        return None;
    }
    let plain = Url::parse(&format!("http://{input}")).ok()?;
    match (plain.host().is_some_and(local), input.contains('.')) {
        (true, _) => Some(plain),
        (false, true) => Url::parse(&format!("https://{input}")).ok(),
        (false, false) => None,
    }
}

fn openable(url: &Url) -> bool {
    OPENABLE_SCHEMES.contains(&url.scheme()) || Page::of(url).is_some()
}

impl Destination {
    pub fn url(self) -> Url {
        match self {
            Destination::Address(url) | Destination::Search(url) => url,
        }
    }
}

pub fn address(input: &str) -> Option<Url> {
    let input = input.trim();
    let explicit = Url::parse(input).ok().filter(openable);
    explicit.or_else(|| host_like(input))
}

pub fn destination(input: &str, search: &Search) -> Destination {
    match address(input) {
        Some(url) => Destination::Address(url),
        None => Destination::Search(search.url(input.trim())),
    }
}

pub fn upgraded(url: &Url) -> Option<Url> {
    let insecure = url.scheme() == "http" && !url.host().is_some_and(local);
    let mut secure = url.clone();
    (insecure && secure.set_scheme("https").is_ok()).then_some(secure)
}

const WEB_SCHEMES: [&str; 2] = ["http", "https"];
const WWW: &str = "www.";

fn web_display(url: &Url) -> String {
    let host = url.host_str().unwrap_or_default();
    let site = host.strip_prefix(WWW).unwrap_or(host);
    let port = &url[Position::AfterHost..Position::BeforePath];
    let path = url.path();
    let path = path.strip_suffix('/').unwrap_or(path);
    let tail = &url[Position::AfterPath..];
    format!("{site}{port}{path}{tail}")
}

pub fn display(address: &str) -> String {
    match Url::parse(address) {
        Ok(url) if WEB_SCHEMES.contains(&url.scheme()) => web_display(&url),
        _ => address.to_owned(),
    }
}
