use std::sync::{LazyLock, RwLock};

use magpie_engine::blocker::Popups;

static POPUPS: LazyLock<RwLock<Popups>> = LazyLock::new(RwLock::default);

pub fn adopt(snapshot: &[u8]) {
    let Ok(popups) = Popups::from_snapshot(snapshot) else {
        return;
    };
    *POPUPS.write().expect("popup lock poisoned") = popups;
}

pub fn blocks(target: &str, opener: &str) -> bool {
    POPUPS
        .read()
        .expect("popup lock poisoned")
        .blocks(target, opener)
}
