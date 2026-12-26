use serde_json::Value;
use url::Url;
use uuid::{Uuid, Variant};

use super::{Context, Layer};

pub(super) fn v4(id: Uuid) -> bool {
    id.get_version_num() == 4 && id.get_variant() == Variant::RFC4122
}

pub(super) fn uuid(text: &str) -> bool {
    Uuid::parse_str(text).is_ok_and(|id| v4(id) && id.to_string() == text)
}

fn slug(text: &str) -> bool {
    !text.is_empty()
        && text.bytes().all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'-' | b'_' | b'.')
        })
}

pub(super) fn base(text: &str) -> bool {
    let Some((id, revision)) = text.split_once('@') else {
        return false;
    };
    if revision.starts_with('0')
        || revision.is_empty()
        || !revision.bytes().all(|c| c.is_ascii_digit())
    {
        return false;
    }
    id.strip_prefix("preset:").is_some_and(slug) || id.strip_prefix("blueprint:").is_some_and(uuid)
}

fn template(text: &str) -> bool {
    let Ok(url) = Url::parse(text) else {
        return false;
    };
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
        && text.matches("{query}").count() == 1
        && !url.host_str().is_some_and(|host| host.contains("{query}"))
}

#[derive(Clone, Copy, Debug)]
pub enum Key<'a> {
    Value(&'a str),
    Slot(&'a str),
    Binding(&'a str),
    Boost(&'a str),
    Search(&'a str),
}

impl<'a> Key<'a> {
    pub(super) fn section(self) -> &'static str {
        match self {
            Self::Value(_) => "values",
            Self::Slot(_) => "slots",
            Self::Binding(_) => "bindings",
            Self::Boost(_) => "boosts",
            Self::Search(_) => "search",
        }
    }

    pub(super) fn name(self) -> &'a str {
        match self {
            Self::Value(id)
            | Self::Slot(id)
            | Self::Binding(id)
            | Self::Boost(id)
            | Self::Search(id) => id,
        }
    }

    pub(super) fn owns(self, field: &str) -> bool {
        match self {
            Self::Slot(_) => matches!(field, "state" | "surface" | "after" | "action"),
            Self::Binding(_) => matches!(field, "state" | "action"),
            Self::Boost(_) => matches!(field, "state" | "origin" | "selector" | "style"),
            Self::Search(_) => matches!(field, "state" | "template"),
            Self::Value(_) => true,
        }
    }

    pub(super) fn allowed(self, layer: Layer) -> bool {
        let last = match self {
            Self::Value("search.default") | Self::Search(_) => Layer::Profile,
            Self::Value(
                "appearance.theme"
                | "appearance.palette"
                | "chrome.sidebar_side"
                | "chrome.address_edge"
                | "chrome.menu_style"
                | "archive.after_hours",
            )
            | Self::Slot(_)
            | Self::Binding(_) => Layer::Space,
            _ => Layer::Site,
        };
        layer <= last
    }

    pub(super) fn valid(self, value: &Value, context: &Context) -> bool {
        let text = value.as_str();
        let state = value.get("state").and_then(Value::as_str);
        let action = value
            .get("action")
            .and_then(Value::as_str)
            .is_some_and(slug);
        match self {
            Self::Value("appearance.theme") => matches!(text, Some("system" | "light" | "dark")),
            Self::Value("appearance.palette" | "search.default") => text.is_some_and(slug),
            Self::Value("chrome.sidebar_side") => matches!(text, Some("left" | "right")),
            Self::Value("chrome.address_edge") => matches!(text, Some("top" | "bottom")),
            Self::Value("chrome.menu_style") => matches!(text, Some("sheet" | "popup")),
            Self::Value("archive.after_hours") => matches!(value.as_u64(), Some(0 | 12 | 24 | 168)),
            Self::Value("media.autoplay") => matches!(text, Some("allow" | "muted_only" | "block")),
            Self::Value("permission.notifications") => {
                matches!(text, Some("ask" | "quiet" | "block"))
            }
            Self::Value("links.external") => {
                matches!(text, Some("ask" | "browser" | "verified_app"))
            }
            Self::Value(
                "shield.enabled"
                | "shield.annoyances"
                | "shield.cookie_banners"
                | "privacy.https_only"
                | "privacy.strip_tracking",
            ) => value.is_boolean(),
            Self::Value(_) => false,
            Self::Slot(id) => {
                slug(id)
                    && (state == Some("hide")
                        || (state == Some("place")
                            && action
                            && matches!(
                                value.get("surface").and_then(Value::as_str),
                                Some("menu" | "quick" | "toolbar" | "context" | "command")
                            )
                            && value.get("after").is_some_and(|after| {
                                after.is_null() || after.as_str().is_some_and(slug)
                            })))
            }
            Self::Binding(id) => {
                (id.starts_with("key:") || id.starts_with("gesture:"))
                    && (state == Some("unbind") || (state == Some("bind") && action))
            }
            Self::Boost(id) => {
                uuid(id)
                    && (state == Some("disable")
                        || (state == Some("apply")
                            && value
                                .get("origin")
                                .and_then(Value::as_str)
                                .is_some_and(|origin| {
                                    context
                                        .site
                                        .as_deref()
                                        .and_then(|site| site.splitn(3, ':').nth(2))
                                        == Some(origin)
                                })
                            && value
                                .get("selector")
                                .and_then(Value::as_str)
                                .is_some_and(|s| !s.is_empty())
                            && matches!(
                                value.get("style").and_then(Value::as_str),
                                Some("hide" | "dim" | "high_contrast" | "large_text")
                            )))
            }
            Self::Search(id) => {
                uuid(id)
                    && (state == Some("disable")
                        || (state == Some("use")
                            && value
                                .get("template")
                                .and_then(Value::as_str)
                                .is_some_and(template)))
            }
        }
    }
}
