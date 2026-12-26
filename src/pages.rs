/**
 * SHORT README
 *
 * This file contains all of the pages that exist for rusume.
 * Personally, for myself the importance of 
 *
 * This file contains most of the init functions and logic
 * that is outside of types and
 * This is it.
 * A simple main.rs file that defines your HTML and content.
 *
 * All you need to edit if you want to restructure how the
 * resume is presented and what exactly you want on there
 * or redact. In order to build and test any of this after
 * your changes, simply type 'make test' or 'make build'
 * for each respective task.
 */
use maud::{DOCTYPE, Html, html};

// Home Page (Links to both /resume/bob and /resume)
pub fn home(page: &HomePage) -> Html {}

// Resume (Bob Variant)
pub fn bob_resume(page: &HomePage) -> Html {}

// Resume (Non Bob Variant)
pub fn resume(page: &HomePage) -> Html {}
