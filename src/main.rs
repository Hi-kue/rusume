/**
 * SHORT README
 *
 * Welcome to the main file for the rusume!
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
use maud::{DOCTYPE, Html, HtmlLazy, html};

fn main() {
    let name = "Lyra";
    let template = html! {
        p { "Hi, " (name) "!" }
    };
    println!("{}", template.into_string()); // This works returns Hi Lyra  in <p> tags!
}
