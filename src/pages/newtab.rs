use serde_json::{Value, json};

use super::link::shortcuts;
use crate::storage::session::{Session, Space};

pub fn newtab_payload(session: &Session, space: &Space) -> Value {
    json!({
        "space": space.name,
        "favorites": shortcuts(session.favorites_for(space)),
    })
}
