use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use magpie::storage::writer::Writer;
use magpie_engine::file;

#[test]
fn saves_wait_in_the_background_and_a_flush_writes_only_the_latest() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("session.json");
    let writes = Arc::new(AtomicUsize::new(0));
    let writer = Writer::spawn().unwrap();
    for value in 1..=3u32 {
        let writes = Arc::clone(&writes);
        writer.save(path.clone(), move |path| {
            writes.fetch_add(1, Ordering::SeqCst);
            file::save(path, &value)
        });
    }

    assert!(!path.exists());
    writer.flush().unwrap();

    assert_eq!(file::read::<u32>(&path).unwrap(), Some(3));
    assert_eq!(writes.load(Ordering::SeqCst), 1);
}

#[test]
fn a_flush_reports_a_failed_write_and_still_writes_the_rest() {
    let folder = tempfile::tempdir().unwrap();
    let saved = folder.path().join("settings.json");
    let writer = Writer::spawn().unwrap();
    writer.save(folder.path().join("archive.json"), |_| {
        Err(io::Error::other("disk full"))
    });
    writer.save(saved.clone(), |path| file::save(path, &"kept"));

    assert!(writer.flush().is_err());
    assert_eq!(
        file::read::<String>(&saved).unwrap().as_deref(),
        Some("kept")
    );
    assert!(writer.flush().is_ok());
}
