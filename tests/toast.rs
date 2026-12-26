use std::time::{Duration, Instant};

use magpie::{
    storage::{
        archive::Batch,
        session::{SpaceId, TabId},
    },
    ui::{
        DownloadId,
        toast::{ACTION_LINGER, DOWNLOAD_LINGER, NOTICE_LINGER, ToastKind, ToastState},
    },
};

#[test]
fn notice_toast_schedules_brief_expiry_immediately() {
    let start = Instant::now();
    let state = ToastState::new(ToastKind::Notice("Copied Current URL".to_owned()), start);

    assert_eq!(state.expires_at(), Some(start + NOTICE_LINGER));
    assert!(!state.is_expired(start + NOTICE_LINGER - Duration::from_millis(1)));
    assert!(state.is_expired(start + NOTICE_LINGER));
    assert_eq!(state.take_undo_batch(), None);
}

#[test]
fn download_toast_waits_for_settle_before_expiring() {
    let start = Instant::now();
    let mut state = ToastState::new(ToastKind::Download(DownloadId(7)), start);

    assert_eq!(state.expires_at(), None);
    assert!(!state.is_expired(start + Duration::from_secs(60)));

    let settled_at = start + Duration::from_secs(10);
    assert_eq!(state.settle(settled_at), Some(DOWNLOAD_LINGER));
    assert_eq!(state.settle(settled_at + Duration::from_secs(1)), None);
    assert!(!state.is_expired(settled_at + DOWNLOAD_LINGER - Duration::from_millis(1)));
    assert!(state.is_expired(settled_at + DOWNLOAD_LINGER));
}

#[test]
fn undo_archive_toast_lingers_and_yields_batch() {
    let start = Instant::now();
    let batch = Batch {
        space: SpaceId(3),
        tabs: vec![TabId(1), TabId(2)],
        active: Some(TabId(2)),
    };
    let state = ToastState::new(
        ToastKind::UndoArchive {
            message: "Archived 2 tabs".to_owned(),
            batch: batch.clone(),
        },
        start,
    );

    assert_eq!(state.expires_at(), Some(start + ACTION_LINGER));
    assert!(!state.is_expired(start + ACTION_LINGER - Duration::from_millis(1)));
    assert!(state.is_expired(start + ACTION_LINGER));
    assert_eq!(state.take_undo_batch(), Some(batch));
}
