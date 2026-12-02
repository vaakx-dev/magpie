use url::{Url, form_urlencoded};

use magpie_shield::host::within;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Referrer {
    Keep,
    Trim(String),
    Remove,
}

const WEB_SCHEMES: [&str; 2] = ["http", "https"];
const SECURE_SCHEME: &str = "https";
const INSECURE_SCHEME: &str = "http";
const CAMPAIGN_PREFIX: &str = "utm_";
const CLICK_IDS: [&str; 20] = [
    "fbclid",
    "gclid",
    "gclsrc",
    "dclid",
    "gbraid",
    "wbraid",
    "msclkid",
    "mc_cid",
    "mc_eid",
    "igshid",
    "yclid",
    "twclid",
    "ttclid",
    "li_fat_id",
    "_hsenc",
    "_hsmi",
    "mkt_tok",
    "oly_anon_id",
    "oly_enc_id",
    "vero_id",
];
const SITE_PARAMS: [(&str, &str); 3] = [
    ("youtube.com", "si"),
    ("youtu.be", "si"),
    ("spotify.com", "si"),
];

fn key(pair: &str) -> String {
    form_urlencoded::parse(pair.as_bytes())
        .next()
        .map(|(key, _)| key.to_lowercase())
        .unwrap_or_default()
}

fn tracks(key: &str, host: &str) -> bool {
    key.starts_with(CAMPAIGN_PREFIX)
        || CLICK_IDS.contains(&key)
        || SITE_PARAMS
            .iter()
            .any(|(site, param)| *param == key && within(host, site))
}

pub fn stripped(url: &Url) -> Option<Url> {
    if !WEB_SCHEMES.contains(&url.scheme()) {
        return None;
    }
    let (Some(host), Some(query)) = (url.host_str(), url.query()) else {
        return None;
    };
    let pairs = query.split('&');
    let kept: Vec<&str> = pairs
        .clone()
        .filter(|pair| !tracks(&key(pair), host))
        .collect();
    if kept.len() == pairs.count() {
        return None;
    }
    let mut clean = url.clone();
    clean.set_query((!kept.is_empty()).then(|| kept.join("&")).as_deref());
    Some(clean)
}

fn downgrade(from: &Url, to: &Url) -> bool {
    from.scheme() == SECURE_SCHEME && to.scheme() == INSECURE_SCHEME
}

pub fn referrer(referrer: &Url, destination: &Url) -> Referrer {
    if downgrade(referrer, destination) {
        return Referrer::Remove;
    }
    let origin = referrer.origin();
    if !origin.is_tuple() || origin == destination.origin() {
        return Referrer::Keep;
    }
    let trimmed = format!("{}/", origin.ascii_serialization());
    match trimmed == referrer.as_str() {
        true => Referrer::Keep,
        false => Referrer::Trim(trimmed),
    }
}
