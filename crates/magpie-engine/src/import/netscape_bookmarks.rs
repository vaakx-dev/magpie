use std::fmt::Write;

use serde::{Deserialize, Serialize};

const HEADER: &str = "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n\
<META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n\
<TITLE>Bookmarks</TITLE>\n\
<H1>Bookmarks</H1>\n\
<DL><p>\n";

const FOOTER: &str = "</DL><p>\n";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkLink {
    pub title: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_at: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkFolder {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_at: Option<u64>,
    #[serde(default)]
    pub items: Vec<BookmarkItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BookmarkItem {
    Link(BookmarkLink),
    Folder(BookmarkFolder),
}

fn escape_html(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn unescape_html(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn write_items(output: &mut String, items: &[BookmarkItem], depth: usize) {
    let indent = "    ".repeat(depth);
    for item in items {
        match item {
            BookmarkItem::Link(link) => {
                let href = escape_html(&link.url);
                let title = escape_html(&link.title);
                match link.added_at {
                    Some(timestamp) => {
                        let _ = writeln!(
                            output,
                            "{indent}<DT><A HREF=\"{href}\" ADD_DATE=\"{timestamp}\">{title}</A>"
                        );
                    }
                    None => {
                        let _ = writeln!(output, "{indent}<DT><A HREF=\"{href}\">{title}</A>");
                    }
                }
            }
            BookmarkItem::Folder(folder) => {
                let title = escape_html(&folder.title);
                match folder.added_at {
                    Some(timestamp) => {
                        let _ = writeln!(
                            output,
                            "{indent}<DT><H3 ADD_DATE=\"{timestamp}\">{title}</H3>"
                        );
                    }
                    None => {
                        let _ = writeln!(output, "{indent}<DT><H3>{title}</H3>");
                    }
                }
                let _ = writeln!(output, "{indent}<DL><p>");
                write_items(output, &folder.items, depth + 1);
                let _ = writeln!(output, "{indent}</DL><p>");
            }
        }
    }
}

pub fn export_netscape_html(items: &[BookmarkItem]) -> String {
    let mut output = String::from(HEADER);
    write_items(&mut output, items, 1);
    output.push_str(FOOTER);
    output
}

fn extract_attribute(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let needle = format!("{}=", name.to_ascii_lowercase());
    let start = lower.find(&needle)? + needle.len();
    let rest = tag[start..].trim_start();
    if let Some(after_quote) = rest.strip_prefix('"') {
        let end = after_quote.find('"')?;
        return Some(unescape_html(&after_quote[..end]));
    }
    if let Some(after_quote) = rest.strip_prefix('\'') {
        let end = after_quote.find('\'')?;
        return Some(unescape_html(&after_quote[..end]));
    }
    let end = rest
        .find(|ch: char| ch.is_whitespace() || ch == '>')
        .unwrap_or(rest.len());
    Some(unescape_html(&rest[..end]))
}

fn extract_tag_content(line: &str, open: &str, close: &str) -> Option<(String, String)> {
    let lower = line.to_ascii_lowercase();
    let start = lower.find(open)?;
    let after_open = start + open.len();
    let tag_end_rel = lower[after_open..].find('>')?;
    let tag_end = after_open + tag_end_rel;
    let attrs = &line[after_open..tag_end];
    let content_start = tag_end + 1;
    let close_rel = lower[content_start..].find(close)?;
    let content = unescape_html(line[content_start..content_start + close_rel].trim());
    Some((attrs.to_owned(), content))
}

fn push_item(stack: &mut [BookmarkFolder], root: &mut Vec<BookmarkItem>, item: BookmarkItem) {
    match stack.last_mut() {
        Some(folder) => folder.items.push(item),
        None => root.push(item),
    }
}

pub fn parse_netscape_html(html: &str) -> Vec<BookmarkItem> {
    let mut root = Vec::new();
    let mut stack: Vec<BookmarkFolder> = Vec::new();
    let mut pending_folder: Option<BookmarkFolder> = None;

    for raw_line in html.lines() {
        let line = raw_line.trim();
        let lower = line.to_ascii_lowercase();

        if lower.contains("<dl") {
            if let Some(folder) = pending_folder.take() {
                stack.push(folder);
            }
            continue;
        }

        if lower.contains("</dl>") {
            if let Some(folder) = pending_folder.take() {
                push_item(&mut stack, &mut root, BookmarkItem::Folder(folder));
            }
            if let Some(finished) = stack.pop() {
                push_item(&mut stack, &mut root, BookmarkItem::Folder(finished));
            }
            continue;
        }

        if let Some((attrs, title)) = extract_tag_content(line, "<h3", "</h3>") {
            if let Some(orphan) = pending_folder.take() {
                push_item(&mut stack, &mut root, BookmarkItem::Folder(orphan));
            }
            let added_at =
                extract_attribute(&attrs, "add_date").and_then(|value| value.parse::<u64>().ok());
            pending_folder = Some(BookmarkFolder {
                title,
                added_at,
                items: Vec::new(),
            });
            continue;
        }

        if let Some((attrs, title)) = extract_tag_content(line, "<a", "</a>") {
            if let Some(orphan) = pending_folder.take() {
                push_item(&mut stack, &mut root, BookmarkItem::Folder(orphan));
            }
            let Some(url) = extract_attribute(&attrs, "href").filter(|url| !url.is_empty()) else {
                continue;
            };
            let added_at =
                extract_attribute(&attrs, "add_date").and_then(|value| value.parse::<u64>().ok());
            push_item(
                &mut stack,
                &mut root,
                BookmarkItem::Link(BookmarkLink {
                    title,
                    url,
                    added_at,
                }),
            );
        }
    }

    if let Some(orphan) = pending_folder.take() {
        push_item(&mut stack, &mut root, BookmarkItem::Folder(orphan));
    }
    while let Some(finished) = stack.pop() {
        push_item(&mut stack, &mut root, BookmarkItem::Folder(finished));
    }

    root
}
