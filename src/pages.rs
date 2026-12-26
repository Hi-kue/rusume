//! SHORT README
//!
//! This file contains all of the pages that
//! exist for the rusume. Edit this file if
//! you want to restructure how your resume
//! is presented. The text itself comes from
//! the candidate.json file, so you don't
//! need to touch any Rust to change it. Here
//! are the pages and where they live:
//!
//! Home page, links to both resumes.
//!
//! $ /
//!
//! Technical resume, for engineers.
//!
//! $ /resume
//!
//! Non-technical resume, for recruiters.
//!
//! $ /resume/overview
//!
//! Test your changes.
//!
//! $ make test
use maud::{DOCTYPE, Html, html};

// Home Page (Links to both /resume/overview and /resume)
pub fn home(page: &HomePage) -> Html {}

// Resume (Non Technical Variant)
pub fn non_tech_resume(page: &HomePage) -> Html {}

// Resume (Technical Variant)
pub fn tech_resume(page: &HomePage) -> Html {}
