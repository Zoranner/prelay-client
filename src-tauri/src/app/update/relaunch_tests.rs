use std::fs;

use tempfile::tempdir;

use super::{
    model::now_millis,
    relaunch::{clear, consume, marker_path, write, write_at},
};

#[test]
fn consumes_matching_recent_marker_once() {
    let directory = tempdir().unwrap();
    write(directory.path(), "0.2.0").unwrap();

    assert!(consume(directory.path(), "0.2.0"));
    assert!(!marker_path(directory.path()).exists());
    assert!(!consume(directory.path(), "0.2.0"));
}

#[test]
fn rejects_old_future_or_unapplied_markers() {
    let directory = tempdir().unwrap();
    let now = now_millis();

    write_at(directory.path(), "0.2.0", now - 11 * 60 * 1000).unwrap();
    assert!(!consume(directory.path(), "0.2.0"));

    write_at(directory.path(), "0.2.0", now + 60_000).unwrap();
    assert!(!consume(directory.path(), "0.2.0"));

    write_at(directory.path(), "0.2.0", now).unwrap();
    assert!(!consume(directory.path(), "0.1.0"));
}

#[test]
fn invalid_marker_is_removed() {
    let directory = tempdir().unwrap();
    fs::create_dir_all(marker_path(directory.path()).parent().unwrap()).unwrap();
    fs::write(marker_path(directory.path()), "{not json").unwrap();

    assert!(!consume(directory.path(), "0.2.0"));
    assert!(!marker_path(directory.path()).exists());
    clear(directory.path()).unwrap();
}
