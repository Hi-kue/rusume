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
//! 1. The home page lives within `/`.
//! 2. The technical resume page (for engineers) lives within `/resume`
//! 3. The non technical resume page (for non engineers) lives within `/resume/overview`
//!
//! When you make any updates to the pages
//! that exist within this file, consider
//! properly testing if your changes are
//! going to run with the following:
//!
//! $ make test
use maud::{DOCTYPE, Html, html};

use crate::types::{Candidate, Education, Experience, Profile};

// Home Page (Links to both /resume/overview and /resume)
pub fn home(c: &Candidate) -> Html {
    let p = &c.profile;
    let title = format!("{} | {}", p.full_name, p.headline);
    let description = format!("Resume of {}, {}.", p.full_name, p.headline);
    page(
        "home",
        &title,
        &description,
        html! {
            header {
                h1 { (p.full_name) }
                p.headline { (p.headline) }
            }
            main.cards {
                a.card href="/resume/overview" {
                    h2 { "Quick overview" }
                    p { "The highlights in plain English." }
                }
                a.card href="/resume" {
                    h2 { "Technical detail" }
                    p { "The full stack, scope and metrics." }
                }
            }
        },
    )
}

// Resume (Non Technical Variant)
pub fn non_tech_resume(c: &Candidate) -> Html {
    let s = &c.skills;
    resume_page(
        &c.profile,
        "Resume Overview",
        html! {
            (education(&c.education))
            (skills(&[
                ("Languages", &s.languages),
                ("Backend", &s.backend),
                ("Databases", &s.databases),
                ("Frontend", &s.frontend),
            ]))
            (experience(&c.experience, |job| &job.non_technical))
        },
    )
}

// Resume (Technical Variant)
pub fn tech_resume(c: &Candidate) -> Html {
    let s = &c.skills;
    resume_page(
        &c.profile,
        "Technical Resume",
        html! {
            (experience(&c.experience, |job| &job.technical))
            (skills(&[
                ("Languages", &s.languages),
                ("Backend", &s.backend),
                ("Databases", &s.databases),
                ("Frontend", &s.frontend),
                ("Cloud & Infrastructure", &s.cloud_infrastructure),
                ("AI & Data", &s.ai_data),
                ("Tools & Practices", &s.tools_practices),
            ]))
            (education(&c.education))
        },
    )
}

pub fn not_found() -> Html {
    page(
        "not-found",
        "Page not found",
        "This page does not exist.",
        html! {
            header {
                h1 { "404" }
                p.headline { "This page does not exist." }
            }
            main { a href="/" { "Back to home" } }
        },
    )
}

/// NOTE: The HTML that every page shares.
fn page(class: &str, title: &str, description: &str, body: Html) -> Html {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                meta name="description" content=(description);
                link rel="stylesheet" href="/css/fonts.css";
                link rel="stylesheet" href="/css/styles.css";
            }
            body class=(class) { (body) }
        }
    }
}

/// NOTE: The header that both resumes share, followed by their sections.
fn resume_page(p: &Profile, name: &str, sections: Html) -> Html {
    let title = format!("{name} | {} | {}", p.full_name, p.headline);
    let description = format!("{name} of {}, {}.", p.full_name, p.headline);
    page(
        "resume",
        &title,
        &description,
        html! {
            header {
                h1 { (p.full_name) }
                p.headline { (p.headline) }
                nav.links {
                    a href="/" { "Home" } " "
                    a href={ "mailto:" (p.public_email) } { "Email" } " "
                    a href=(p.links.linkedin) { "LinkedIn" } " "
                    a href=(p.links.github) { "GitHub" } " "
                    a href=(p.links.personal_site) { "Personal Site" }
                }
                p.location { (p.location) " | " (p.work_authorization.resume_text) }
            }
            main { (sections) }
        },
    )
}

/// NOTE: Jobs with an empty list of bullets are left out.
fn experience(jobs: &[Experience], bullets: fn(&Experience) -> &[String]) -> Html {
    html! {
        section #experience {
            h2 { "Experience" }
            @for job in jobs.iter().filter(|job| !bullets(job).is_empty()) {
                article.entry {
                    div.entry-head {
                        h3 {
                            (job.title)
                            @if job.internship.is_some() { " (Intern to Full-Time)" }
                            " at " (job.company) ", " (job.location)
                        }
                        span.dates {
                            (date(job.internship.as_ref().map_or(&job.start, |i| &i.start)))
                            " to " (date(&job.end))
                        }
                    }
                    ul {
                        @for bullet in bullets(job) { li { (bold(bullet)) } }
                    }
                }
            }
        }
    }
}

fn skills(groups: &[(&str, &[String])]) -> Html {
    html! {
        section #skills {
            h2 { "Skills" }
            ul {
                @for (label, items) in groups.iter().filter(|(_, items)| !items.is_empty()) {
                    li { strong { (label) ":" } " " (items.join(", ")) }
                }
            }
        }
    }
}

fn education(schools: &[Education]) -> Html {
    html! {
        section #education {
            h2 { "Education" }
            @for school in schools {
                article.entry {
                    div.entry-head {
                        h3 { (school.degree) ", " (school.school) ", " (school.location) }
                        span.dates { "Graduated " (date(&school.graduated)) }
                    }
                }
            }
        }
    }
}

/// NOTE: Turns `**word**` into bold text. A `**` without a partner is shown as typed.
pub fn bold(text: &str) -> Html {
    let parts: Vec<&str> = text.split("**").collect();
    html! {
        @for (i, part) in parts.iter().enumerate() {
            @if i % 2 == 0 {
                (part)
            } @else if i + 1 < parts.len() {
                strong { (part) }
            } @else {
                "**" (part)
            }
        }
    }
}

/// NOTE: Turns `2025-08` into `08/2025` and `present` into `Current`. Anything else is shown as typed.
pub fn date(d: &str) -> String {
    let is_number = |s: &str, len| s.len() == len && s.bytes().all(|b| b.is_ascii_digit());
    match d.split_once('-') {
        Some((year, month)) if is_number(year, 4) && is_number(month, 2) => {
            format!("{month}/{year}")
        }
        _ if d == "present" => "Current".to_string(),
        _ => d.to_string(),
    }
}
