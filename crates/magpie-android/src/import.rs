use magpie_engine::import::{
    BookmarkItem, export_netscape_html, parse_csv_passwords, parse_netscape_html,
};

pub fn csv_passwords(csv: &str) -> String {
    serde_json::to_string(&parse_csv_passwords(csv)).expect("csv import serializes")
}

pub fn import_bookmarks_html(html: &str) -> String {
    serde_json::to_string(&parse_netscape_html(html)).expect("bookmarks serialize")
}

pub fn export_bookmarks_html(items_json: &str) -> Option<String> {
    let items: Vec<BookmarkItem> = serde_json::from_str(items_json).ok()?;
    Some(export_netscape_html(&items))
}
