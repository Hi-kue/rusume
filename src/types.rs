//! SHORT README
//!
//! This file contains the structure that we
//! expect the candidate.json file to have.
//! Only the fields that the rusume uses are
//! listed, anything else is ignored. Your
//! private phone and email are left out on
//! purpose so no page can ever show them.
//! Here are the steps to add a new field:
//!
//! Add the field to your candidate.json file.
//!
//! $ nano candidate.json
//!
//! Add the same field to the template.
//!
//! $ nano candidate.jsonc
//!
//! Add the field to its struct in this file.
//!
//! $ nano src/types.rs
//!
//! Test your changes.
//!
//! $ make test
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Candidate {
    pub profile: Profile,
    pub skills: Skills,
    pub experience: Vec<Experience>,
    pub education: Vec<Education>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub full_name: String,
    pub headline: String,
    pub location: String,
    pub public_email: String,
    pub links: Links,
    pub work_authorization: WorkAuthorization,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Links {
    pub linkedin: String,
    pub github: String,
    pub personal_site: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkAuthorization {
    pub resume_text: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Skills {
    pub languages: Vec<String>,
    pub backend: Vec<String>,
    pub databases: Vec<String>,
    pub frontend: Vec<String>,
    pub cloud_infrastructure: Vec<String>,
    pub ai_data: Vec<String>,
    pub tools_practices: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Experience {
    pub company: String,
    pub title: String,
    pub start: String,
    pub end: String,
    pub location: String,
    /// NOTE: Bullets for /resume, and empty list will hide the job from the page.
    pub technical: Vec<String>,
    /// NOTE: Bullets for /resume/overview, and empty list will hide the job from the page.
    pub non_technical: Vec<String>,
    pub internship: Option<Internship>,
}

#[derive(Debug, Deserialize)]
pub struct Internship {
    pub start: String,
}

#[derive(Debug, Deserialize)]
pub struct Education {
    pub school: String,
    pub location: String,
    pub degree: String,
    pub graduated: String,
}
