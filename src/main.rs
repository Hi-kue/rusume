//! SHORT README
//!
//! Welcome to the main file for rusume!
//!
//! This file contains the starting point of
//! the entire codebase. It loads the
//! candidate.json file and stops with an
//! error if something is wrong with it. Here
//! is where to go for everything else:
//!
//! 1. Change what your resume says within `candidate.json`;
//! 2. Change how the pages are laid out or add pages in `src/pages.rs`.
//! 3. Test your changes using `make test`.
//! 4. Run rusume using `cargo run` or `make run`.
use std::{path::Path, process::ExitCode};

use rusume::{io, pages};

fn run() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let candidate = io::load(&root.join("candidate.json"))?;
    println!("Loaded {} jobs.", candidate.experience.len());
    let pages = [
        ("index.html", pages::home(&candidate)),
        ("resume/index.html", pages::tech_resume(&candidate)),
        (
            "resume/overview/index.html",
            pages::non_tech_resume(&candidate),
        ),
        ("404.html", pages::not_found()),
    ];
    io::write_site(root, &pages)
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
