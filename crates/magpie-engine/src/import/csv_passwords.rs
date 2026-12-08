use serde::{Deserialize, Serialize};
use url::Url;

const BOM: char = '\u{feff}';

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CsvFormat {
    Chrome,
    Firefox,
    Bitwarden,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedLogin {
    pub name: String,
    pub url: String,
    pub username: String,
    pub password: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub totp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CsvImport {
    pub format: Option<CsvFormat>,
    pub logins: Vec<ImportedLogin>,
    pub skipped: usize,
}

struct Columns {
    format: CsvFormat,
    kind: Option<usize>,
    name: Option<usize>,
    url: Option<usize>,
    username: Option<usize>,
    password: Option<usize>,
    totp: Option<usize>,
    notes: Option<usize>,
}

fn parse_rows(input: &str) -> Vec<Vec<String>> {
    let text = input.strip_prefix(BOM).unwrap_or(input);
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
            continue;
        }
        match ch {
            '"' if field.is_empty() => in_quotes = true,
            ',' => {
                row.push(std::mem::take(&mut field));
            }
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            '\n' => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            other => field.push(other),
        }
    }

    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

fn find_column(headers: &[String], names: &[&str]) -> Option<usize> {
    headers
        .iter()
        .position(|header| names.iter().any(|name| header == name))
}

fn detect_columns(header_row: &[String]) -> Columns {
    let normalized: Vec<String> = header_row
        .iter()
        .map(|cell| cell.trim().to_ascii_lowercase())
        .collect();

    if normalized.iter().any(|column| column == "login_uri")
        || normalized.iter().any(|column| column == "login_username")
    {
        return Columns {
            format: CsvFormat::Bitwarden,
            kind: find_column(&normalized, &["type"]),
            name: find_column(&normalized, &["name"]),
            url: find_column(&normalized, &["login_uri"]),
            username: find_column(&normalized, &["login_username"]),
            password: find_column(&normalized, &["login_password"]),
            totp: find_column(&normalized, &["login_totp"]),
            notes: find_column(&normalized, &["notes"]),
        };
    }

    if normalized.iter().any(|column| column == "httprealm")
        || normalized.iter().any(|column| column == "formactionorigin")
    {
        return Columns {
            format: CsvFormat::Firefox,
            kind: None,
            name: find_column(&normalized, &["name"]),
            url: find_column(&normalized, &["url"]),
            username: find_column(&normalized, &["username"]),
            password: find_column(&normalized, &["password"]),
            totp: None,
            notes: None,
        };
    }

    let url = find_column(&normalized, &["url", "origin", "website"]);
    let username = find_column(&normalized, &["username", "login", "email"]);
    let password = find_column(&normalized, &["password"]);
    let format = match (url, username, password) {
        (Some(_), Some(_), Some(_)) => CsvFormat::Chrome,
        _ => CsvFormat::Unknown,
    };

    Columns {
        format,
        kind: None,
        name: find_column(&normalized, &["name", "title"]),
        url,
        username,
        password,
        totp: find_column(&normalized, &["totp", "otp"]),
        notes: find_column(&normalized, &["note", "notes"]),
    }
}

fn cell(row: &[String], index: Option<usize>) -> String {
    index
        .and_then(|column| row.get(column))
        .map(|value| value.trim().to_owned())
        .unwrap_or_default()
}

fn optional_cell(row: &[String], index: Option<usize>) -> Option<String> {
    let value = cell(row, index);
    (!value.is_empty()).then_some(value)
}

fn fallback_name(url: &str, username: &str) -> String {
    if let Ok(parsed) = Url::parse(url)
        && let Some(host) = parsed.host_str()
    {
        return host.trim_start_matches("www.").to_owned();
    }
    if !url.is_empty() {
        return url.to_owned();
    }
    username.to_owned()
}

fn is_blank(row: &[String]) -> bool {
    row.iter().all(|value| value.trim().is_empty())
}

pub fn parse_csv_passwords(csv: &str) -> CsvImport {
    let rows = parse_rows(csv);
    let Some((header, body)) = rows.split_first() else {
        return CsvImport::default();
    };
    let columns = detect_columns(header);
    if columns.format == CsvFormat::Unknown {
        return CsvImport {
            format: Some(CsvFormat::Unknown),
            logins: Vec::new(),
            skipped: body.iter().filter(|row| !is_blank(row)).count(),
        };
    }

    let mut logins = Vec::new();
    let mut skipped = 0;

    for row in body {
        if is_blank(row) {
            continue;
        }
        if let Some(kind_index) = columns.kind {
            let kind = cell(row, Some(kind_index));
            if !kind.is_empty() && !kind.eq_ignore_ascii_case("login") {
                skipped += 1;
                continue;
            }
        }
        let url = cell(row, columns.url);
        let username = cell(row, columns.username);
        let password = cell(row, columns.password);
        if username.is_empty() && password.is_empty() {
            skipped += 1;
            continue;
        }
        let raw_name = cell(row, columns.name);
        let name = match raw_name.is_empty() {
            true => fallback_name(&url, &username),
            false => raw_name,
        };
        logins.push(ImportedLogin {
            name,
            url,
            username,
            password,
            totp: optional_cell(row, columns.totp),
            notes: optional_cell(row, columns.notes),
        });
    }

    CsvImport {
        format: Some(columns.format),
        logins,
        skipped,
    }
}
