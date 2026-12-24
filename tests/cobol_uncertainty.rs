//! COBOL measured calls (cobol/): the generator, the -U copybook, the test programs and the example.
//!
//! A test that needs cobc or the built C library says so and returns when it is absent;
//! the gate builds both first. Each test names the criterion it proves.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn library_dir() -> Option<PathBuf> {
    let dir = root().join("target/release");
    let found = ["so", "dylib", "a"]
        .iter()
        .any(|e| dir.join(format!("libricemath_extreme_capi.{e}")).is_file());
    found.then_some(dir)
}

/// Compile the sources with cobc and run the program with `stdin`; None when a tool is absent.
fn build_and_run(name: &str, sources: &[&str], stdin: &str) -> Option<String> {
    if Command::new("cobc").arg("--version").output().is_err() {
        eprintln!("cobc is absent: {name} skipped");
        return None;
    }
    let Some(lib) = library_dir() else {
        eprintln!("the C library is not built: {name} skipped");
        return None;
    };
    let out = root().join("target/cobol/rust_test");
    std::fs::create_dir_all(&out).unwrap();
    let exe = out.join(name);
    let build = Command::new("cobc")
        .args([
            "-x",
            "-free",
            "-static",
            "-Wall",
            "-Wno-others",
            "-I",
            "cobol/copy",
            "-o",
        ])
        .arg(&exe)
        .args(sources)
        .arg("-L")
        .arg(&lib)
        .arg("-lricemath_extreme_capi")
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        exe.is_file(),
        "cobc failed:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let mut child = Command::new(&exe)
        .env("LD_LIBRARY_PATH", &lib)
        .current_dir(root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let run = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&run.stdout).into_owned();
    assert!(
        run.status.success(),
        "{name} failed:\n{text}\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    Some(text)
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap()
}

/// Given the C header and the generator, when it is checked, then the copybook is current
/// and each in-scope function has a -U entry that names its C _propagate call.
#[test]
fn cobol_generator_is_current_and_has_u_entries() {
    let check = Command::new("python3")
        .args(["-I", "cobol/tools/gen.py", "--check"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    let copy = read("cobol/copy/rmuncert.cpy");
    let entries = copy
        .lines()
        .filter(|l| l.starts_with("01 RM-") && l.ends_with("-U."))
        .count();
    assert_eq!(entries, 17);
    assert_eq!(copy.matches("_propagate\".").count(), 17);
    assert!(copy.contains("RM-GEV-RETURN-LEVEL-U-NAME-1 PIC X(12) VALUE \"period\"."));
}

/// Given the reference table, when the uncertain calls run in COBOL, then value, std_dev and
/// gradient agree with it (deviation 0.1 on every input, independent).
#[test]
fn cobol_agrees_with_the_reference_table() {
    let copy = read("cobol/copy/rmuncert.cpy");
    let known = |name: &str| {
        copy.contains(&format!(
            "01 RM-{}-U.",
            name.to_uppercase().replace('_', "-")
        ))
    };
    let table = read("tests/data/uncertain_reference.tsv");
    let mut input = String::new();
    let mut rows = Vec::new();
    for line in table.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        if !known(f[0]) || f.len() < 4 || f.len() % 2 != 0 {
            continue;
        }
        let n = (f.len() - 2) / 2;
        let parsed: Option<Vec<f64>> = f[1..].iter().map(|x| x.parse().ok()).collect();
        let Some(p) = parsed else { continue };
        input += &format!("{} {} {}\n", f[0], n, f[1..=n].join(" "));
        rows.push((f[0].to_string(), n, p));
    }
    assert!(rows.len() > 100, "reference rows: {}", rows.len());
    let Some(text) = build_and_run(
        "uncertain",
        &["cobol/test/uncertain.cob", "cobol/test/udispatch.cob"],
        &input,
    ) else {
        return;
    };
    assert!(text.contains("uncertain: all checks passed"), "{text}");
    let got: Vec<Vec<&str>> = text
        .lines()
        .filter(|l| l.starts_with("ROW "))
        .map(|l| l.split_whitespace().collect())
        .collect();
    assert_eq!(got.len(), rows.len());
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1e-3);
    for (g, (name, n, p)) in got.iter().zip(&rows) {
        let nums: Vec<f64> = g[2..].iter().map(|x| x.parse().unwrap()).collect();
        assert_eq!(g[1], *name);
        assert_eq!(nums[0], 0.0, "{name}: status");
        let (value, std, grad) = (nums[2], nums[3], &nums[4..4 + n]);
        assert!(close(value, p[*n]), "{name}: value {value} vs {}", p[*n]);
        for (i, gi) in grad.iter().enumerate() {
            assert!(
                close(*gi, p[n + 1 + i]),
                "{name}: gradient {i}: {gi} vs {}",
                p[n + 1 + i]
            );
        }
        let want = 0.1 * p[n + 1..].iter().map(|x| x * x).sum::<f64>().sqrt();
        assert!(close(std, want), "{name}: std_dev {std} vs {want}");
    }
}

/// Given errors, near limits, jumps and bad deviations, when the COBOL test runs, then the
/// failures name their reasons and the near-limit call gives its result with the input named.
#[test]
fn cobol_errors_notes_and_seams() {
    let Some(text) = build_and_run(
        "uncertain_scenarios",
        &["cobol/test/uncertain.cob", "cobol/test/udispatch.cob"],
        "",
    ) else {
        return;
    };
    assert!(text.contains("std_dev error: std_dev"), "{text}");
    assert!(text.contains("core error: must be finite"), "{text}");
    assert!(text.contains("jump:"), "{text}");
    assert!(text.contains("all checks passed"), "{text}");
}

/// Given the COBOL example, when it runs, then it shows the value, the deviation, the note
/// text, the named input and the std_dev error; the plain example still runs unchanged.
#[test]
fn cobol_examples_run() {
    let Some(text) = build_and_run("uncertain_example", &["cobol/example/uncertain.cob"], "")
    else {
        return;
    };
    assert!(text.contains("note text: near_limit"), "{text}");
    assert!(text.contains("near_limit input: scale"), "{text}");
    assert!(text.contains("error field: std_dev"), "{text}");
    assert!(text.contains("std_dev:"), "{text}");
    assert!(read("cobol/example/quickstart.cob").contains("rm_extreme_gev_return_level"));
}
