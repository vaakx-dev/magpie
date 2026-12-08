use url::{Host, Position, Url, form_urlencoded};

use crate::{config::Search, internal::Page};

pub enum Destination {
    Address(Url),
    Search(Url),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeywordHit {
    pub tag: &'static str,
    pub name: &'static str,
    pub query: String,
    pub url: Url,
}

struct Keyword {
    tags: &'static [&'static str],
    name: &'static str,
    home: &'static str,
    template: &'static str,
}

const KEYWORDS: [Keyword; 10] = [
    Keyword {
        tags: &["yt", "youtube"],
        name: "YouTube",
        home: "https://www.youtube.com/",
        template: "https://www.youtube.com/results?search_query=%s",
    },
    Keyword {
        tags: &["gh", "github"],
        name: "GitHub",
        home: "https://github.com/",
        template: "https://github.com/search?q=%s",
    },
    Keyword {
        tags: &["w", "wiki"],
        name: "Wikipedia",
        home: "https://en.wikipedia.org/",
        template: "https://en.wikipedia.org/w/index.php?search=%s",
    },
    Keyword {
        tags: &["r", "reddit"],
        name: "Reddit",
        home: "https://www.reddit.com/",
        template: "https://www.reddit.com/search/?q=%s",
    },
    Keyword {
        tags: &["g", "google"],
        name: "Google",
        home: "https://www.google.com/",
        template: "https://www.google.com/search?q=%s",
    },
    Keyword {
        tags: &["ddg"],
        name: "DuckDuckGo",
        home: "https://duckduckgo.com/",
        template: "https://duckduckgo.com/?q=%s",
    },
    Keyword {
        tags: &["mdn"],
        name: "MDN",
        home: "https://developer.mozilla.org/",
        template: "https://developer.mozilla.org/en-US/search?q=%s",
    },
    Keyword {
        tags: &["crates"],
        name: "crates.io",
        home: "https://crates.io/",
        template: "https://crates.io/search?q=%s",
    },
    Keyword {
        tags: &["npm"],
        name: "npm",
        home: "https://www.npmjs.com/",
        template: "https://www.npmjs.com/search?q=%s",
    },
    Keyword {
        tags: &["maps"],
        name: "Google Maps",
        home: "https://maps.google.com/",
        template: "https://www.google.com/maps/search/%s",
    },
];

pub fn keyword_search(input: &str) -> Option<KeywordHit> {
    let trimmed = input.trim();
    let rest = trimmed.strip_prefix('@')?;
    let (raw_tag, raw_query) = match rest.split_once(char::is_whitespace) {
        Some((tag, query)) => (tag, query.trim()),
        None => (rest, ""),
    };
    let keyword = KEYWORDS.iter().find(|keyword| {
        keyword
            .tags
            .iter()
            .any(|tag| tag.eq_ignore_ascii_case(raw_tag))
    })?;
    let url = match raw_query.is_empty() {
        true => Url::parse(keyword.home).ok()?,
        false => {
            let encoded: String = form_urlencoded::byte_serialize(raw_query.as_bytes()).collect();
            Url::parse(&keyword.template.replace("%s", &encoded)).ok()?
        }
    };
    Some(KeywordHit {
        tag: keyword.tags[0],
        name: keyword.name,
        query: raw_query.to_owned(),
        url,
    })
}

const OPENABLE_SCHEMES: [&str; 5] = ["http", "https", "data", "file", "view-source"];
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
    if let Some(hit) = keyword_search(input) {
        return Destination::Search(hit.url);
    }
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
