use magpie_engine::{
    backup::{
        BACKUP_FORMAT, BackupError, BackupFavorite, BackupPlatform, BackupSpace,
        CrossPlatformBackup,
    },
    import::{BookmarkFolder, BookmarkItem, BookmarkLink},
};
use serde_json::json;

#[test]
fn cross_platform_backup_v2_round_trips_all_portable_fields() {
    let mut backup = CrossPlatformBackup::new(BackupPlatform::Windows);
    backup.spaces.push(BackupSpace {
        id: "work".to_owned(),
        name: "Work".to_owned(),
        theme: Some("slate".to_owned()),
        private: false,
    });
    backup.favorites.push(BackupFavorite {
        title: "Docs".to_owned(),
        url: "https://docs.example.com".to_owned(),
        space_id: Some("work".to_owned()),
    });
    backup.bookmarks.push(BookmarkItem::Folder(BookmarkFolder {
        title: "Reading".to_owned(),
        added_at: None,
        items: vec![BookmarkItem::Link(BookmarkLink {
            title: "Guide".to_owned(),
            url: "https://guide.example.com".to_owned(),
            added_at: Some(1_700_000_000),
        })],
    }));
    backup.settings.search_engine = Some("duckduckgo".to_owned());
    backup.settings.shield_enabled = Some(true);
    backup.settings.paused_sites.insert("local.test".to_owned());
    backup.custom_filters.add_rule("||ads.example^");
    backup
        .custom_filters
        .add_subscription("Custom", "https://lists.example/custom.txt");
    backup.platform_data = Some(json!({ "windows_only": true }));

    let serialized = backup.to_json_pretty().unwrap();
    let parsed = CrossPlatformBackup::parse(&format!("\u{feff}{serialized}")).unwrap();
    assert_eq!(parsed, backup);
}

#[test]
fn cross_platform_backup_reads_legacy_android_v1_and_windows_v1() {
    let android_v1 = json!({
        "app": "magpie",
        "format": 1,
        "platform": "android",
        "settings": {
            "searchEngine": "kagi",
            "theme": "dark",
            "adBlock": true,
            "httpsOnly": true,
            "stripTracking": true,
            "globalPrivacyControl": false,
            "pausedSites": ["bank.example"],
            "focusRules": ["youtube.shorts"]
        },
        "spaces": [
            { "id": "default", "name": "Personal", "theme": "ocean", "profile": "regular" },
            { "id": "priv", "name": "Private", "profile": "private" }
        ],
        "favorites": [
            { "title": "News", "url": "https://news.example", "spaceId": "default" }
        ]
    })
    .to_string();

    let from_android = CrossPlatformBackup::parse(&android_v1).unwrap();
    assert_eq!(from_android.format, BACKUP_FORMAT);
    assert_eq!(from_android.source_platform, BackupPlatform::Android);
    assert_eq!(from_android.spaces.len(), 2);
    assert!(from_android.spaces[1].private);
    assert_eq!(from_android.favorites.len(), 1);
    assert_eq!(from_android.settings.search_engine.as_deref(), Some("kagi"));
    assert_eq!(from_android.settings.shield_enabled, Some(true));
    assert!(from_android.settings.paused_sites.contains("bank.example"));

    let windows_v1 = json!({
        "app": "magpie",
        "format": 1,
        "settings": "theme = \"light\"",
        "sponsorblock": "enabled = true",
        "session": {
            "spaces": [
                {
                    "id": 1,
                    "name": "Main",
                    "theme": "light",
                    "favorites": [
                        { "url": "https://magpie.example", "title": "Magpie" }
                    ],
                    "pinned": [
                        {
                            "kind": "tab",
                            "id": 10,
                            "name": "Pinned Site",
                            "panes": [{ "url": "https://pinned.example", "title": "Pinned" }],
                            "focused": 0,
                            "last_active": 1
                        }
                    ],
                    "today": []
                }
            ],
            "active": 1
        }
    })
    .to_string();

    let from_windows = CrossPlatformBackup::parse(&windows_v1).unwrap();
    assert_eq!(from_windows.source_platform, BackupPlatform::Windows);
    assert_eq!(from_windows.spaces.len(), 1);
    assert_eq!(from_windows.spaces[0].id, "1");
    assert_eq!(from_windows.favorites.len(), 1);
    assert_eq!(from_windows.bookmarks.len(), 1);
    assert_eq!(
        from_windows.settings.sponsorblock.as_deref(),
        Some("enabled = true")
    );
}

#[test]
fn cross_platform_backup_rejects_foreign_and_newer_formats() {
    assert!(matches!(
        CrossPlatformBackup::parse(r#"{"app":"other","format":2}"#),
        Err(BackupError::NotMagpie)
    ));
    assert!(matches!(
        CrossPlatformBackup::parse(r#"{"app":"magpie","format":99}"#),
        Err(BackupError::NewerFormat(99))
    ));
    assert!(matches!(
        CrossPlatformBackup::parse("not json"),
        Err(BackupError::Unreadable(_))
    ));
}
