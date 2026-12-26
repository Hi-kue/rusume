use std::{fs, path::PathBuf};

use rusume::io::load;

const FIXTURE: &str = include_str!("fixture.json");

/// NOTE: An empty folder of its own for each test, since tests run in parallel.
fn temp_dir(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rusume-{test}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn json_file(test: &str, content: &str) -> PathBuf {
    let path = temp_dir(test).join("candidate.json");
    fs::write(&path, content).unwrap();
    path
}

#[test]
fn load_reads_fixture() {
    let c = load(&json_file("reads", FIXTURE)).unwrap();
    assert_eq!(c.experience.len(), 3);
    assert!(c.experience[1].non_technical.is_empty());
    assert!(c.experience[2].internship.is_some());
}

#[test]
fn load_accepts_bom() {
    assert!(load(&json_file("bom", &format!("\u{feff}{FIXTURE}"))).is_ok());
}

#[test]
fn load_names_missing_list() {
    let typo = FIXTURE.replacen("\"nonTechnical\"", "\"nonTechnicle\"", 1);
    let err = load(&json_file("typo", &typo)).unwrap_err();
    for part in ["candidate.json", "`nonTechnical`", "line"] {
        assert!(err.contains(part), "{part:?} not in {err:?}");
    }
}

#[test]
fn load_names_missing_file() {
    let err = load(&temp_dir("missing").join("candidate.json")).unwrap_err();
    assert!(err.contains("candidate.json"), "{err:?}");
}
