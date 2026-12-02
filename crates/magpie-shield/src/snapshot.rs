use std::fmt;

use adblock::engine::DeserializationError;

#[derive(Debug)]
pub enum SnapshotError {
    Malformed,
    Engine(DeserializationError),
}

const LENGTH_BYTES: usize = size_of::<u32>();

impl fmt::Display for SnapshotError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed => formatter.write_str("malformed snapshot"),
            Self::Engine(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for SnapshotError {}

pub(crate) fn join(popups: &str, engine: &[u8]) -> Vec<u8> {
    let length = u32::try_from(popups.len()).expect("popup rules fit in a snapshot");
    [&length.to_le_bytes()[..], popups.as_bytes(), engine].concat()
}

pub(crate) fn split(snapshot: &[u8]) -> Result<(&str, &[u8]), SnapshotError> {
    let (length, rest) = snapshot
        .split_first_chunk::<LENGTH_BYTES>()
        .ok_or(SnapshotError::Malformed)?;
    let length =
        usize::try_from(u32::from_le_bytes(*length)).map_err(|_| SnapshotError::Malformed)?;
    let (popups, engine) = rest
        .split_at_checked(length)
        .ok_or(SnapshotError::Malformed)?;
    let popups = str::from_utf8(popups).map_err(|_| SnapshotError::Malformed)?;
    Ok((popups, engine))
}
