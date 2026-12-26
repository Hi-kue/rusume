//! SHORT README
//!
//! This file contains the script that reads
//! and loads the candidate.json file that
//! exists within the root of this entire
//! codebase. If you don't have it already
//! created prior to running the rusume
//! project, it will fail. Here are the steps
//! that you need to take to ensure you have
//! the candidate.json file created:
//!
//! Create the candidate.json file using `cp`.
//!
//! $ cp candidate.jsonc candidate.json
//!
//! Populate the candidate.json file with content.
//!
//! $ nano candidate.json
//!
//! Save the candidate.json file.
//!
//! $ `CTRL + X`, Type `Y`, Press `Enter`
//!
//! Run rusume.
//!
//! $ make run
//!
//! To deploy rusume, run the following command:
//!
//! $ make deploy
use std::{fs, path::Path};

use maud::Html;

use crate::types::Candidate;

/// NOTE: Loads and reads the candidate.json file into structured types.rs file.
pub fn load(path: &Path) -> Result<Candidate, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    // NOTE: Some Windows editors save a byte order mark, which serde_json rejects.
    let text = text.trim_start_matches('\u{feff}');
    let json: Vec<&str> = text.lines().map(strip_comment).collect();
    serde_json::from_str(&json.join("\n")).map_err(|e| format!("{}: {e}", path.display()))
}

/// NOTE:
/// Copies what exists inside public/ into dist/ dir during make deploy/run,
/// then writes the pages, so public/css/styles.css is served at /css/styles.css.
pub fn write_site(root: &Path, pages: &[(&str, Html)]) -> Result<(), String> {
    let dist = root.join("dist");
    copy_dir(&root.join("public"), &dist)?;
    for (name, page) in pages {
        let path = dist.join(name);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        }
        fs::write(&path, page.clone().into_string())
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    let entries = fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))?;
    fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for entry in entries {
        let source = entry
            .map_err(|e| format!("{}: {e}", from.display()))?
            .path();
        let target = to.join(source.file_name().unwrap_or_default());
        if source.is_dir() {
            copy_dir(&source, &target)?;
        } else {
            fs::copy(&source, &target).map_err(|e| format!("{}: {e}", source.display()))?;
        }
    }
    Ok(())
}

/// NOTE: Cuts a `//` comment off the end of a line, but keeps slashes inside strings, such as https://.
fn strip_comment(line: &str) -> &str {
    let (mut in_string, mut escaped) = (false, false);
    for (i, c) in line.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if in_string => escaped = true,
            '"' => in_string = !in_string,
            '/' if !in_string && line[i..].starts_with("//") => return &line[..i],
            _ => {}
        }
    }
    line
}
