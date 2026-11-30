use std::thread;

use magpie_engine::file;

const WRITERS: usize = 8;
const ROUNDS: usize = 25;

#[test]
fn concurrent_saves_to_one_file_all_land_whole() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("state.json");
    thread::scope(|scope| {
        for writer in 0..WRITERS {
            let path = &path;
            scope.spawn(move || {
                for round in 0..ROUNDS {
                    file::save(path, &vec![writer; round + 1]).unwrap();
                }
            });
        }
    });
    let saved: Vec<usize> = file::read(&path).unwrap().unwrap();
    assert_eq!(saved.len(), ROUNDS);
    assert!(saved.iter().all(|writer| *writer == saved[0]));
    let leftovers = std::fs::read_dir(folder.path()).unwrap().count();
    assert_eq!(leftovers, 1);
}
