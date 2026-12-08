use std::collections::BTreeSet;

use serde_json::{Map, Value};

use crate::{
    blocker::CustomFilters,
    import::{BookmarkFolder, BookmarkItem, BookmarkLink},
};

use super::{
    BACKUP_APP, BACKUP_FORMAT, BackupError, BackupFavorite, BackupPlatform, BackupSpace,
    CrossPlatformBackup, PortableSettings,
};

fn string_field(map: &Map<String, Value>, key: &str) -> Option<String> {
    map.get(key)?.as_str().map(str::to_owned)
}

fn bool_field(map: &Map<String, Value>, key: &str) -> Option<bool> {
    map.get(key)?.as_bool()
}

fn string_set_field(map: &Map<String, Value>, key: &str) -> BTreeSet<String> {
    map.get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn parse_android_v1(root: &Map<String, Value>) -> Result<CrossPlatformBackup, BackupError> {
    let mut spaces = Vec::new();
    if let Some(raw_spaces) = root.get("spaces").and_then(Value::as_array) {
        for entry in raw_spaces {
            let Some(object) = entry.as_object() else {
                continue;
            };
            let id = string_field(object, "id").unwrap_or_default();
            let name = string_field(object, "name").unwrap_or_default();
            if id.is_empty() && name.is_empty() {
                continue;
            }
            let private = object
                .get("profile")
                .and_then(Value::as_str)
                .is_some_and(|profile| profile.eq_ignore_ascii_case("private"));
            spaces.push(BackupSpace {
                id,
                name,
                theme: string_field(object, "theme"),
                private,
            });
        }
    }

    let mut favorites = Vec::new();
    if let Some(raw_favorites) = root.get("favorites").and_then(Value::as_array) {
        for entry in raw_favorites {
            let Some(object) = entry.as_object() else {
                continue;
            };
            let Some(url) = string_field(object, "url").filter(|url| !url.is_empty()) else {
                continue;
            };
            let title = string_field(object, "title").unwrap_or_else(|| url.clone());
            let space_id =
                string_field(object, "spaceId").or_else(|| string_field(object, "space"));
            favorites.push(BackupFavorite {
                title,
                url,
                space_id,
            });
        }
    }

    let mut settings = PortableSettings::default();
    if let Some(raw_settings) = root.get("settings").and_then(Value::as_object) {
        settings.search_engine = string_field(raw_settings, "searchEngine")
            .or_else(|| string_field(raw_settings, "search_engine"));
        settings.theme = string_field(raw_settings, "theme");
        settings.shield_enabled = bool_field(raw_settings, "adBlock")
            .or_else(|| bool_field(raw_settings, "shield_enabled"));
        settings.https_only = bool_field(raw_settings, "httpsOnly")
            .or_else(|| bool_field(raw_settings, "https_only"));
        settings.strip_tracking = bool_field(raw_settings, "stripTracking")
            .or_else(|| bool_field(raw_settings, "strip_tracking"));
        settings.global_privacy_control = bool_field(raw_settings, "globalPrivacyControl")
            .or_else(|| bool_field(raw_settings, "global_privacy_control"));
        settings.paused_sites = string_set_field(raw_settings, "pausedSites");
        settings.focus_rules = string_set_field(raw_settings, "focusRules");
        settings.sponsorblock = string_field(raw_settings, "sponsorblock");
    }

    Ok(CrossPlatformBackup {
        app: BACKUP_APP.to_owned(),
        format: BACKUP_FORMAT,
        source_platform: BackupPlatform::Android,
        spaces,
        favorites,
        bookmarks: Vec::new(),
        settings,
        custom_filters: CustomFilters::default(),
        platform_data: root.get("settings").cloned(),
    })
}

fn convert_windows_pinned(item: &Value) -> Option<BookmarkItem> {
    let object = item.as_object()?;
    match object.get("kind").and_then(Value::as_str)? {
        "tab" => {
            let panes = object.get("panes")?.as_array()?;
            let first = panes.first()?.as_object()?;
            let url = string_field(first, "url").filter(|url| !url.is_empty())?;
            let title = string_field(object, "name")
                .or_else(|| string_field(first, "title"))
                .unwrap_or_else(|| url.clone());
            Some(BookmarkItem::Link(BookmarkLink {
                title,
                url,
                added_at: None,
            }))
        }
        "folder" => {
            let title = string_field(object, "name").unwrap_or_default();
            let items = object
                .get("items")
                .and_then(Value::as_array)
                .map(|children| children.iter().filter_map(convert_windows_pinned).collect())
                .unwrap_or_default();
            Some(BookmarkItem::Folder(BookmarkFolder {
                title,
                added_at: None,
                items,
            }))
        }
        _ => None,
    }
}

fn parse_windows_v1(root: &Map<String, Value>) -> Result<CrossPlatformBackup, BackupError> {
    let mut spaces = Vec::new();
    let mut favorites = Vec::new();
    let mut bookmarks = Vec::new();

    if let Some(raw_spaces) = root
        .get("session")
        .and_then(Value::as_object)
        .and_then(|session| session.get("spaces"))
        .and_then(Value::as_array)
    {
        for entry in raw_spaces {
            let Some(object) = entry.as_object() else {
                continue;
            };
            let id = object
                .get("id")
                .map(|value| match value {
                    Value::String(text) => text.clone(),
                    other => other.to_string(),
                })
                .unwrap_or_default();
            let name = string_field(object, "name").unwrap_or_default();
            spaces.push(BackupSpace {
                id: id.clone(),
                name: name.clone(),
                theme: string_field(object, "theme"),
                private: false,
            });
            if let Some(raw_favorites) = object.get("favorites").and_then(Value::as_array) {
                for favorite in raw_favorites {
                    let Some(fav_obj) = favorite.as_object() else {
                        continue;
                    };
                    let Some(url) = string_field(fav_obj, "url").filter(|url| !url.is_empty())
                    else {
                        continue;
                    };
                    let title = string_field(fav_obj, "title").unwrap_or_else(|| url.clone());
                    favorites.push(BackupFavorite {
                        title,
                        url,
                        space_id: (!id.is_empty()).then(|| id.clone()),
                    });
                }
            }
            if let Some(raw_pinned) = object.get("pinned").and_then(Value::as_array) {
                let items: Vec<BookmarkItem> = raw_pinned
                    .iter()
                    .filter_map(convert_windows_pinned)
                    .collect();
                if !items.is_empty() {
                    bookmarks.push(BookmarkItem::Folder(BookmarkFolder {
                        title: name,
                        added_at: None,
                        items,
                    }));
                }
            }
        }
    }

    let settings = PortableSettings {
        sponsorblock: string_field(root, "sponsorblock"),
        ..PortableSettings::default()
    };

    let mut platform_map = Map::new();
    for key in ["settings", "sponsorblock", "session"] {
        if let Some(value) = root.get(key) {
            platform_map.insert(key.to_owned(), value.clone());
        }
    }

    Ok(CrossPlatformBackup {
        app: BACKUP_APP.to_owned(),
        format: BACKUP_FORMAT,
        source_platform: BackupPlatform::Windows,
        spaces,
        favorites,
        bookmarks,
        settings,
        custom_filters: CustomFilters::default(),
        platform_data: (!platform_map.is_empty()).then_some(Value::Object(platform_map)),
    })
}

pub(super) fn parse_v1(root: &Map<String, Value>) -> Result<CrossPlatformBackup, BackupError> {
    if root
        .get("platform")
        .and_then(Value::as_str)
        .is_some_and(|platform| platform.eq_ignore_ascii_case("android"))
    {
        return parse_android_v1(root);
    }
    if root.contains_key("session") {
        return parse_windows_v1(root);
    }
    Err(BackupError::UnsupportedLegacy)
}
