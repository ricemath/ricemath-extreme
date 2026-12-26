//! The examples of docs/guide/numbers-with-an-uncertainty.md: each printed output is on the page.

use core::fmt::Write;

use ricemath_extreme::uncertain::Measured;
use ricemath_extreme::{gev_return_level, gev_return_level_u};

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

fn m(value: f64, sd: f64) -> Measured<f64> {
    Measured::new(value, sd).unwrap()
}

fn plain_line() -> String {
    let level = gev_return_level(100.0_f64, 10.0, 2.0, 0.1).unwrap();
    format!("100-block return level: {level:.4}")
}

fn uncertain_lines(scale: f64) -> String {
    let r = gev_return_level_u(m(100.0, 0.0), m(10.0, 0.5), m(scale, 0.1), m(0.1, 0.02)).unwrap();
    let mut text = format!("level: {:.4} +/- {:.4}", r.value, r.std_dev);
    if let Some(w) = r.warning {
        let _ = write!(text, "\nwarning: {w}");
    }
    text
}

fn on_page(text: &str) {
    // The printed text is in a block of the page, after a line with `output`.
    let blocks: Vec<&str> = PAGE.split("```").collect();
    assert!(
        blocks
            .iter()
            .any(|b| b.starts_with("text\n") && b[5..].trim_end() == text),
        "output not on the page: {text}"
    );
}

#[test]
fn plain_example_output_is_on_the_page() {
    // Given the plain example, when it runs, then its output is the output on the page.
    on_page(&plain_line());
}

#[test]
fn uncertain_example_output_is_on_the_page() {
    // Given the uncertain example, when it runs, then its output is the output on the page.
    on_page(&uncertain_lines(2.0));
}

#[test]
fn warning_example_output_is_on_the_page() {
    // Given a scale that is 1.5 standard deviations from its limit, then the page shows the warning.
    on_page(&uncertain_lines(0.15));
}

#[test]
fn value_bits_are_the_plain_bits() {
    // Given the uncertain call, when the value is read, then it has the bits of the plain call.
    let plain = gev_return_level(100.0_f64, 10.0, 2.0, 0.1).unwrap();
    let r = gev_return_level_u(m(100.0, 0.0), m(10.0, 0.5), m(2.0, 0.1), m(0.1, 0.02)).unwrap();
    assert_eq!(plain.to_bits(), r.value.to_bits());
}

#[test]
fn page_order_and_second_section() {
    // Given the page, when headings are read, then the second one is the no-change section.
    let heads: Vec<&str> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(heads[1], "## Without uncertainty nothing changes");
}
