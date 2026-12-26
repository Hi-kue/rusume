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
//! $ cp candidate.jsonrc candidate.json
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

use crate::types::Candidate;

/// NOTE: Loads and reads the candidate.json file into structured types.rs file.
pub fn load(path: &Path) -> Result<Candidate, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    // NOTE: Some Windows editors save a byte order mark, which serde_json rejects.
    let json = text.trim_start_matches('\u{feff}');
    serde_json::from_str(json).map_err(|e| format!("{}: {e}", path.display()))
}
