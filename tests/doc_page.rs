//! Check the approachable page structure and its accessible drawing.

const PAGE: &str = include_str!("../docs/pages/functions.md");

#[test]
fn overview_has_tasks_audience_topics_and_call_map() {
    let overview = PAGE.split("## Words to know").next().unwrap();
    for label in [
        "**What you can do with it:**",
        "**Who uses it:**",
        "**Main topics:**",
    ] {
        assert!(overview.contains(label), "missing {label}");
    }
    assert!(overview.contains("https://en.wikipedia.org/wiki/"));
    assert!(overview.contains("<abbr title=\""));
    assert!(PAGE.contains("## How the parts fit together"));
}

#[test]
fn every_function_has_detail_and_links_to_another_function() {
    for section in PAGE.split("\n### ").skip(1) {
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
    for name in ["extreme-workflow", "event-selection"] {
        let path = format!("docs/images/{name}.svg");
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
            PAGE.contains(&format!("](../images/{name}.svg)")),
            "{path}: reference"
        );
    }
}
