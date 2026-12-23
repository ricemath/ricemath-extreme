//! Check the approachable page structure and its accessible drawing.

fn page() -> Option<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/functions.md");
    if path.exists() {
        Some(std::fs::read_to_string(path).unwrap())
    } else {
        assert!(
            std::env::var_os("RICEMATH_REPO_TESTS").is_none(),
            "repository page missing"
        );
        None
    }
}

#[test]
fn overview_has_tasks_audience_topics_and_call_map() {
    let Some(page) = page() else { return };
    let overview = page.split("## Words to know").next().unwrap();
    for label in [
        "**What you can do with it:**",
        "**Who uses it:**",
        "**Main topics:**",
    ] {
        assert!(overview.contains(label), "missing {label}");
    }
    let opening = overview
        .split("## In plain words\n\n")
        .nth(1)
        .unwrap()
        .split("\n\n")
        .next()
        .unwrap();
    assert!(opening.matches('.').count() <= 2);
    for (label, next, min, max) in [
        ("**What you can do with it:**", "**Who uses it:**", 3, 8),
        ("**Who uses it:**", "**Main topics:**", 2, 5),
    ] {
        let body = overview
            .split(label)
            .nth(1)
            .unwrap()
            .split(next)
            .next()
            .unwrap();
        assert!((min..=max).contains(&body.lines().filter(|line| line.starts_with("- ")).count()));
    }
    let topics = overview
        .split("**Main topics:**")
        .nth(1)
        .unwrap()
        .split("For example")
        .next()
        .unwrap();
    for line in topics.lines().filter(|line| line.starts_with("- ")) {
        assert!(line.contains("https://en.wikipedia.org/wiki/"), "{line}");
    }
    assert!(overview.contains("<abbr title=\""));
    assert!(page.contains("## How the parts fit together"));
}

#[test]
fn every_function_has_detail_and_links_to_another_function() {
    let Some(page) = page() else { return };
    for section in page.split("\n### ").skip(1) {
        let (name, body) = section.split_once('\n').unwrap();
        for label in [
            "In plain words",
            "Inputs",
            "Result",
            "It fails when",
            "Method",
            "More detail",
            "How it fits",
        ] {
            assert!(body.contains(&format!("**{label}:**")), "{name}: {label}");
        }
        let detail = body
            .split("**More detail:**")
            .nth(1)
            .unwrap()
            .split("**How it fits:**")
            .next()
            .unwrap();
        let sentences =
            detail.matches(". ").count() + usize::from(detail.trim_end().ends_with('.'));
        assert!(
            (2..=6).contains(&sentences),
            "{name}: {sentences} detail sentences"
        );
        let fits = body
            .split("**How it fits:**")
            .nth(1)
            .unwrap()
            .split("\n\n")
            .next()
            .unwrap();
        assert!(fits.contains("](#"), "{name}: no related function link");
        assert!(!fits.contains(&format!("](#{name})")), "{name}: self link");
    }
}

#[test]
fn drawings_have_accessibility_text_and_safe_local_markup() {
    let Some(page) = page() else { return };
    for name in ["extreme-workflow", "event-selection"] {
        let path = format!("{}/docs/images/{name}.svg", env!("CARGO_MANIFEST_DIR"));
        let svg = std::fs::read_to_string(&path).unwrap();
        assert!(svg.len() <= 40 * 1024, "{path}: too large");
        assert!(
            svg.contains("<title") && svg.contains("<desc"),
            "{path}: descriptions"
        );
        assert!(
            !svg.contains("<script") && !svg.contains("href="),
            "{path}: active content"
        );
        for attribute in svg.split_whitespace() {
            assert!(
                !(attribute.starts_with("on") && attribute.contains('=')),
                "{path}: event"
            );
        }
        assert!(
            page.contains(&format!("](../images/{name}.svg)")),
            "{path}: reference"
        );
    }
}

#[test]
fn glossary_entries_have_reading_links_or_hover_definitions() {
    let Some(page) = page() else { return };
    let glossary = page
        .split("## Words to know")
        .nth(1)
        .unwrap()
        .split("## How the parts fit together")
        .next()
        .unwrap();
    for line in glossary.lines().filter(|line| line.starts_with("- ")) {
        assert!(
            line.contains("https://en.wikipedia.org/wiki/") || line.contains("<abbr title=\""),
            "{line}"
        );
    }
    for tail in page.split("](#").skip(1) {
        let anchor = tail.split(')').next().unwrap();
        assert!(
            page.contains(&format!("### {anchor}\n")),
            "missing {anchor}"
        );
    }
}
