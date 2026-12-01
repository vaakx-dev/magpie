use super::Asset;

const SHA256_HEX_LENGTH: usize = 64;
const SINGLE_SUFFIX: &str = ".sha256";
const LISTS: [&str; 3] = ["checksums.txt", "sha256sums", "sha256sums.txt"];
const BINARY_MARKER: char = '*';
const PATH_SEPARATORS: [char; 2] = ['/', '\\'];

fn single_for(asset: &Asset, name: &str) -> bool {
    asset
        .name
        .eq_ignore_ascii_case(&format!("{name}{SINGLE_SUFFIX}"))
}

fn list(asset: &Asset) -> bool {
    LISTS
        .iter()
        .any(|list| asset.name.eq_ignore_ascii_case(list))
}

pub fn listing<'a>(assets: &'a [Asset], name: &str) -> Option<&'a Asset> {
    assets
        .iter()
        .find(|asset| single_for(asset, name))
        .or_else(|| assets.iter().find(|asset| list(asset)))
}

fn hash(text: &str) -> Option<String> {
    let valid =
        text.len() == SHA256_HEX_LENGTH && text.chars().all(|digit| digit.is_ascii_hexdigit());
    valid.then(|| text.to_ascii_lowercase())
}

fn file_name(field: &str) -> &str {
    let unmarked = field.strip_prefix(BINARY_MARKER).unwrap_or(field);
    unmarked.rsplit(PATH_SEPARATORS).next().unwrap_or(unmarked)
}

fn entry(line: &str, name: &str) -> Option<String> {
    let (digest, file) = line.trim().split_once(char::is_whitespace)?;
    let digest = hash(digest)?;
    (file_name(file.trim_start()) == name).then_some(digest)
}

pub fn sha256(listing: &str, name: &str) -> Option<String> {
    listing.lines().find_map(|line| entry(line, name))
}
