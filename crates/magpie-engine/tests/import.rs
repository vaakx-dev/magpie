use magpie_engine::import::{
    BookmarkFolder, BookmarkItem, BookmarkLink, CsvFormat, export_netscape_html,
    parse_csv_passwords, parse_netscape_html,
};

#[test]
fn csv_importer_parses_chrome_edge_firefox_and_bitwarden_formats() {
    let chrome = "\u{feff}name,url,username,password,note\n\
Example,https://example.com/login,alice,\"p@ss,word\",\"line1\nline2\"\n\
,https://www.sub.example.org/auth,bob,secret,\"\"\n\
Empty,https://skip.example,,,\n";
    let parsed_chrome = parse_csv_passwords(chrome);
    assert_eq!(parsed_chrome.format, Some(CsvFormat::Chrome));
    assert_eq!(parsed_chrome.skipped, 1);
    assert_eq!(parsed_chrome.logins.len(), 2);
    assert_eq!(parsed_chrome.logins[0].password, "p@ss,word");
    assert_eq!(
        parsed_chrome.logins[0].notes.as_deref(),
        Some("line1\nline2")
    );
    assert_eq!(parsed_chrome.logins[1].name, "sub.example.org");

    let firefox = "url,username,password,httpRealm,formActionOrigin,guid\n\
https://mail.example.net,carol,\"quote\"\"pass\",,,abc\n";
    let parsed_firefox = parse_csv_passwords(firefox);
    assert_eq!(parsed_firefox.format, Some(CsvFormat::Firefox));
    assert_eq!(parsed_firefox.logins.len(), 1);
    assert_eq!(parsed_firefox.logins[0].name, "mail.example.net");
    assert_eq!(parsed_firefox.logins[0].password, "quote\"pass");

    let bitwarden = "folder,favorite,type,name,notes,fields,reprompt,login_uri,login_username,login_password,login_totp\n\
,,login,Vault Site,my note,,,https://vault.example,dave,hunter2,JBSWY3DPEHPK3PXP\n\
,,note,Secret Note,not a login,,,,,,,\n";
    let parsed_bw = parse_csv_passwords(bitwarden);
    assert_eq!(parsed_bw.format, Some(CsvFormat::Bitwarden));
    assert_eq!(parsed_bw.skipped, 1);
    assert_eq!(parsed_bw.logins.len(), 1);
    assert_eq!(parsed_bw.logins[0].name, "Vault Site");
    assert_eq!(
        parsed_bw.logins[0].totp.as_deref(),
        Some("JBSWY3DPEHPK3PXP")
    );

    let unknown = "foo,bar\n1,2\n";
    let parsed_unknown = parse_csv_passwords(unknown);
    assert_eq!(parsed_unknown.format, Some(CsvFormat::Unknown));
    assert!(parsed_unknown.logins.is_empty());
    assert_eq!(parsed_unknown.skipped, 1);
}

#[test]
fn netscape_bookmarks_round_trip_nested_folders_and_escaped_entities() {
    let items = vec![
        BookmarkItem::Link(BookmarkLink {
            title: "Docs & Guides <Rust>".to_owned(),
            url: "https://example.com/docs?a=1&b=2".to_owned(),
            added_at: Some(1_700_000_000),
        }),
        BookmarkItem::Folder(BookmarkFolder {
            title: "Work \"2026\"".to_owned(),
            added_at: Some(1_700_000_100),
            items: vec![
                BookmarkItem::Link(BookmarkLink {
                    title: "Tracker".to_owned(),
                    url: "https://tracker.example.com".to_owned(),
                    added_at: None,
                }),
                BookmarkItem::Folder(BookmarkFolder {
                    title: "Nested".to_owned(),
                    added_at: None,
                    items: vec![BookmarkItem::Link(BookmarkLink {
                        title: "Deep".to_owned(),
                        url: "https://deep.example.com".to_owned(),
                        added_at: Some(1_700_000_200),
                    })],
                }),
            ],
        }),
    ];

    let html = export_netscape_html(&items);
    assert!(html.starts_with("<!DOCTYPE NETSCAPE-Bookmark-file-1>"));
    assert!(html.contains("Docs &amp; Guides &lt;Rust&gt;"));
    assert!(html.contains("https://example.com/docs?a=1&amp;b=2"));

    let parsed = parse_netscape_html(&html);
    assert_eq!(parsed, items);
}
