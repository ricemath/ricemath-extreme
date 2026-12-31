//! COBOL measured calls (cobol/): the generator, the -U copybook, the test programs and the example.
//!
//! A test that needs cobc or the built C library says so and returns when it is absent;
//! the gate builds both first. Each test names the criterion it proves.

mod tool_present;
use core::fmt::Write as _;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use tool_present::tool_present;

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
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: cobc"
        );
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
    let child = Command::new(&exe)
        .env("LD_LIBRARY_PATH", &lib)
        .current_dir(root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let run = run_with_input(child, stdin);
    let text = String::from_utf8_lossy(&run.stdout).into_owned();
    assert!(
        run.status.success(),
        "{name} failed:\n{text}\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    Some(text)
}

/// Send input and collect output for a program whose streams can exceed pipe capacity.
fn run_with_input(mut child: Child, input: &str) -> Output {
    let mut stdin = child.stdin.take().unwrap();
    std::thread::scope(|scope| {
        // The child may fill stdout before it has consumed all of stdin.
        let writer = scope.spawn(move || stdin.write_all(input.as_bytes()));
        let output = child.wait_with_output().unwrap();
        writer.join().unwrap().unwrap();
        output
    })
}

/// Given input and output larger than a pipe, when both are streamed, then all bytes return.
#[cfg(unix)]
#[test]
fn cobol_harness_drains_output_while_writing_input() {
    if !tool_present("/bin/cat", "--version") {
        return;
    }
    let input = "reference row\n".repeat(32_768);
    let child = Command::new("/bin/cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let output = run_with_input(child, &input);
    assert!(output.status.success());
    assert_eq!(output.stdout.len(), input.len());
    assert!(output.stdout == input.as_bytes(), "streamed bytes differ");
    assert_eq!(output.stderr.as_slice(), b"");
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap()
}

/// Given the C header and the generator, when it is checked, then the copybook is current
/// and each in-scope function has a -U entry that names its C _propagate call.
#[cfg(unix)]
#[test]
fn cobol_generator_is_current_and_has_u_entries() {
    if !tool_present("python3", "--version") {
        return;
    }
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
    assert_eq!(entries, 25);
    assert_eq!(copy.matches("_propagate\".").count(), 25);
    assert!(copy.contains("RM-GEV-RETURN-LEVEL-U-NAME-1 PIC X(12) VALUE \"period\"."));
}

type Row = (String, usize, usize, Vec<f64>);

fn is_multi(entry: &str) -> bool {
    entry.ends_with("_l_moments") || entry.ends_with("_gradient")
}

/// Compare each COBOL output line with its table row: status, gradient and `std_dev`.
fn check_rows(got: &[Vec<&str>], rows: &[Row]) {
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1e-3);
    for (g, (name, k, n, p)) in got.iter().zip(rows) {
        let suffix = if is_multi(name) {
            format!("#{}", k + 1)
        } else {
            String::new()
        };
        let suffix = if suffix == "#1" {
            String::new()
        } else {
            suffix
        };
        let nums: Vec<f64> = g[2..].iter().map(|x| x.parse().unwrap()).collect();
        assert_eq!(g[1], format!("{name}{suffix}"));
        assert_eq!(nums[0], 0.0, "{name}: status");
        let (std, grad) = (nums[3], &nums[4..4 + n]);
        for (i, gi) in grad.iter().enumerate() {
            assert!(
                close(*gi, p[n + i]),
                "{name}: gradient {i}: {gi} vs {}",
                p[n + i]
            );
        }
        let want = 1e-6 * p[*n..].iter().map(|x| x * x).sum::<f64>().sqrt();
        assert!(close(std, want), "{name}: std_dev {std} vs {want}");
    }
}

/// Given the reference table, when the uncertain calls run in COBOL, then `std_dev` and
/// gradient agree with it (a table row has inputs, then gradient; deviation 1e-6 on every input, independent).
#[test]
fn cobol_agrees_with_the_reference_table() {
    let copy = read("cobol/copy/rmuncert.cpy");
    let known = |name: &str| {
        copy.contains(&format!(
            "01 RM-{}-U.",
            name.to_uppercase().replace('_', "-")
        ))
    };
    // A table name of a three-output function is "gev_l1" (l_moments, output 1) or
    // "gev_return_level_gradient_0" (output 0 of the gradient): map it to (entry, output index).
    let split = |name: &str| -> Option<(String, usize)> {
        if known(name) {
            return Some((name.to_string(), 0));
        }
        for fam in ["gev", "gpd"] {
            for (k, l) in ["l1", "l2", "l3"].iter().enumerate() {
                if name == format!("{fam}_{l}") {
                    return Some((format!("{fam}_l_moments"), k));
                }
            }
            let stem = format!("{fam}_return_level_gradient_");
            if let Some(k) = name.strip_prefix(&stem).and_then(|k| k.parse().ok()) {
                return Some((format!("{fam}_return_level_gradient"), k));
            }
        }
        None
    };
    let table = read("tests/data/uncertain_reference.tsv");
    let mut input = String::new();
    let mut rows = Vec::new();
    for line in table.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let Some((entry, k)) = split(f[0]) else {
            continue;
        };
        if f.len() < 3 || f.len() % 2 != 1 {
            continue;
        }
        let n = (f.len() - 1) / 2;
        let parsed: Option<Vec<f64>> = f[1..].iter().map(|x| x.parse().ok()).collect();
        let Some(p) = parsed else { continue };
        writeln!(input, "{} {} {}", entry, n, f[1..=n].join(" ")).unwrap();
        rows.push((entry, k, n, p));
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
    // One ROW line for each output of a call: three for the three-output functions.
    let all: Vec<Vec<&str>> = text
        .lines()
        .filter(|l| l.starts_with("ROW "))
        .map(|l| l.split_whitespace().collect())
        .collect();
    let mut got = Vec::new();
    let mut at = 0;
    for (name, k, _, _) in &rows {
        let width = if is_multi(name) { 3 } else { 1 };
        got.push(all[at + k].clone());
        at += width;
    }
    assert_eq!(at, all.len());
    check_rows(&got, &rows);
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
/// text, the named input and the `std_dev` error; the plain example still runs unchanged.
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

/// Given the C header, when each function with a `_propagate` form is looked up, then cobol/ has
/// its -U entry, unless it is in the short list with a reason; the list holds no stale name.
/// Removing one -U entry from the copybook fails this test.
#[test]
fn every_c_uncertainty_form_has_a_cobol_entry() {
    // (function, reason it cannot have a -U entry). "Not written yet" is not a reason.
    const CANNOT: &[(&str, &str)] = &[];
    let header = read("capi/include/ricemath_extreme_uncertain.h");
    let copy = read("cobol/copy/rmuncert.cpy");
    let mut names: Vec<String> = Vec::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_extreme_") else {
            continue;
        };
        // The _f32 form is counted with its f64 form.
        if let Some(name) = rest.strip_suffix("_propagate") {
            names.push(name.trim_end_matches("_f32").to_string());
        } else if let Some(name) = rest.strip_suffix("_u") {
            names.push(name.trim_end_matches("_f32").to_string());
        }
    }
    names.sort();
    names.dedup();
    assert!(
        names.len() >= 25,
        "functions with an uncertainty form: {names:?}"
    );
    let mut missing = Vec::new();
    for name in &names {
        let entry = format!("01 RM-{}-U.", name.to_uppercase().replace('_', "-"));
        let call = format!("VALUE Z\"rm_extreme_{name}_propagate\".");
        let has = copy.contains(&entry) && copy.contains(&call);
        let listed = CANNOT.iter().find(|(n, _)| n == name);
        match listed {
            Some((_, reason)) => {
                assert!(reason.len() > 20, "{name}: give a reason");
                assert!(!has, "{name} has an entry: remove it from the list");
            }
            None if !has => missing.push(name.clone()),
            None => {}
        }
    }
    for (name, _) in CANNOT {
        assert!(
            names.iter().any(|n| n == name),
            "{name} is not in the header"
        );
    }
    assert!(missing.is_empty(), "no -U entry in cobol/ for: {missing:?}");
}
