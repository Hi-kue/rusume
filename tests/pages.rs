use rusume::{
    pages::{bold, date, home, non_tech_resume, tech_resume},
    types::Candidate,
};

fn fixture() -> Candidate {
    serde_json::from_str(include_str!("fixture.json")).unwrap()
}

fn home_html() -> String {
    home(&fixture()).into_string()
}

fn tech_html() -> String {
    tech_resume(&fixture()).into_string()
}

fn non_tech_html() -> String {
    non_tech_resume(&fixture()).into_string()
}

/// NOTE: Checks that every part shows up, in the given order.
fn assert_order(html: &str, parts: [&str; 2]) {
    let found = parts.map(|p| html.find(p).unwrap_or_else(|| panic!("{p} is missing")));
    assert!(found.is_sorted(), "{parts:?} are out of order: {found:?}");
}

#[test]
fn bold_marks_pairs() {
    assert_eq!(bold("a **B** c").into_string(), "a <strong>B</strong> c");
}

#[test]
fn bold_unpaired_marker_is_literal() {
    assert_eq!(bold("a **b").into_string(), "a **b");
    assert_eq!(bold("**a** **b").into_string(), "<strong>a</strong> **b");
}

#[test]
fn date_formats() {
    assert_eq!(date("2025-08"), "08/2025");
    assert_eq!(date("present"), "Current");
    for unchanged in ["2025", "", "2025-8x"] {
        assert_eq!(date(unchanged), unchanged);
    }
}

#[test]
fn home_links_to_both_resumes() {
    let html = home_html();
    assert!(html.contains(r#"href="/resume/overview""#));
    assert!(html.contains(r#"href="/resume""#));
}

#[test]
fn private_details_never_rendered() {
    for html in [home_html(), tech_html(), non_tech_html()] {
        assert!(!html.contains("private@example.com"));
        assert!(!html.contains("555-0100"));
        assert!(!html.contains("Private College"));
        assert!(!html.contains("Education"));
    }
    for html in [tech_html(), non_tech_html()] {
        assert!(html.contains("mailto:contact@example.dev"));
    }
}

#[test]
fn bob_never_shown() {
    for html in [home_html(), tech_html(), non_tech_html()] {
        assert!(!html.to_lowercase().contains("bob"));
    }
}

#[test]
fn each_resume_uses_its_own_list() {
    let tech_only = [
        "Techonly Inc",
        "Cut latency by <strong>40%</strong> &lt;fast&gt;",
    ];
    for text in tech_only {
        assert!(tech_html().contains(text), "{text}");
        assert!(!non_tech_html().contains(text), "{text}");
    }
    assert!(non_tech_html().contains("<strong>React</strong>"));
    assert!(!tech_html().contains("<strong>React</strong>"));
}

#[test]
fn text_is_escaped() {
    for html in [tech_html(), non_tech_html()] {
        assert!(html.contains("Acme &amp; Co"));
    }
}

#[test]
fn internship_is_merged() {
    for html in [tech_html(), non_tech_html()] {
        assert!(
            html.contains("Software Engineer (Intern to Full-Time) at Connectome, New York, NY")
        );
        assert!(html.contains("05/2025 to 03/2026"));
    }
}

#[test]
fn section_order() {
    let [experience, skills] = [r#"id="experience""#, r#"id="skills""#];
    assert_order(&tech_html(), [experience, skills]);
    assert_order(&non_tech_html(), [skills, experience]);
}

#[test]
fn empty_skill_group_is_skipped() {
    let html = tech_html();
    assert!(html.contains("Languages"));
    assert!(html.contains("Cloud &amp; Infrastructure"));
    assert!(!html.contains("Databases"));
}

#[test]
fn overview_limits_skills() {
    let html = non_tech_html();
    assert!(html.contains("Languages"));
    assert!(!html.contains("Docker"));
}
