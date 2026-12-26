use std::{fs, path::PathBuf};

use maud::html;
use rusume::io::{load, write_site};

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

#[test]
fn write_site_writes_pages_and_public_files() {
    let root = temp_dir("site");
    fs::create_dir_all(root.join("public/css")).unwrap();
    fs::create_dir_all(root.join("public/fonts")).unwrap();
    fs::write(root.join("public/css/styles.css"), "a{}").unwrap();
    fs::write(root.join("public/fonts/f.ttf"), [0, 159, 255]).unwrap();

    let pages = [
        ("index.html", html! { "home" }),
        ("resume/overview/index.html", html! { "overview" }),
    ];
    write_site(&root, &pages).unwrap();

    let dist = root.join("dist");
    let read = |path: &str| fs::read(dist.join(path)).unwrap();
    assert_eq!(read("index.html"), b"home");
    assert_eq!(read("resume/overview/index.html"), b"overview");
    assert_eq!(read("css/styles.css"), b"a{}");
    assert_eq!(read("fonts/f.ttf"), [0, 159, 255]);
}

#[test]
fn write_site_needs_public_folder() {
    let root = temp_dir("no-public");
    let err = write_site(&root, &[("index.html", html! { "home" })]).unwrap_err();
    assert!(err.contains("public"), "{err:?}");
    assert!(!root.join("dist/index.html").exists());
}

#[test]
fn load_accepts_commented_template() {
    let template = concat!(env!("CARGO_MANIFEST_DIR"), "/candidate.jsonc");
    let c = load(template.as_ref()).unwrap();
    assert_eq!(c.profile.links.github, "https://github.com/johndoe");
}

#[test]
fn load_keeps_slashes_inside_strings() {
    let json = FIXTURE.replace("Deep bullet", r#"Said \"hi\" // still text"#);
    let c = load(&json_file("slashes", &json)).unwrap();
    assert_eq!(c.experience[1].technical[0], r#"Said "hi" // still text"#);
}
