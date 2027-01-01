//! Runs the self-test of `tools/gate_scope.py`, the shorter gate of a review.
//! The test passes with a message when python3 or the file is not there, because the crate
//! package has no tools/ folder.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.exists() {
        eprintln!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let python = match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => "python3",
        _ => {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "MISSING TOOL: python3"
            );
            eprintln!("skipped: python3 is not installed");
            return;
        }
    };
    let out = Command::new(python)
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
        .expect("python3 runs");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "gate_scope self-test failed:\n{text}");
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output:\n{text}"
    );
}

fn check_selection(program: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").exists() {
        return;
    }
    let out = Command::new("python3")
        .args([
            "-I",
            "-c",
            &format!("import runpy\ns = runpy.run_path('tools/gate_scope.py')\n{program}"),
        ])
        .current_dir(root)
        .output()
        .expect("python3 runs the selector");
    assert!(
        out.status.success(),
        "selector regression failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn language_changes_keep_dependencies_and_repository_checks() {
    // Given one binding change, when scoped, then its prerequisites and shared checks run.
    check_selection(
        r#"
assert s['kept'](['kotlin/Functions.kt']) == {'kotlin', 'java'}
assert s['kept'](['php/src/functions.php']) == {'php'}
text = 'step "repository checks: all language bindings"\ntrue\nstep "PHP package tests"\ntrue\nstep "Go: tests"\ntrue\nstep "cargo test"\ntrue\n# A step of a task\nprintf "GATE GREEN\\n"\n'
short, omitted = s['shorten'](text, s['kept'](['php/src/functions.php']))
assert 'repository checks' in short and 'PHP package tests' in short
assert 'Go: tests' in omitted and 'cargo test' in omitted
"#,
    );
}

#[test]
fn tests_only_keep_rust_and_omit_language_bindings() {
    // Given only Rust tests, when scoped, then Rust steps and repository checks remain.
    check_selection(
        r#"
langs = s['kept'](['tests/gpd.rs'])
assert langs == {'rust'}, langs
text = 'step "repository checks: all language bindings"\ntrue\nstep "cargo test"\ntrue\nstep "cargo clippy -D warnings"\ntrue\nstep "PHP package tests"\ntrue\n# A step of a task\nprintf "GATE GREEN\\n"\n'
short, omitted = s['shorten'](text, langs)
assert 'repository checks' in short and 'cargo test' in short and 'cargo clippy' in short
assert 'PHP package tests' in omitted
for path in ['src/gpd.rs', 'capi/src/lib.rs']:
    assert s['kept']([path]) is None
"#,
    );
}

#[test]
fn language_support_paths_have_exact_owners() {
    // Given support files, when classified, then language names use whole path tokens.
    check_selection(
        r"
for path in ['tools/gate.d/50-php.sh', 'tools/language_gaps/php.txt', 'tools/lint/php/config.toml', 'tools/lint/php.toml']:
    assert s['kept']([path]) == {'php'}, path
for path in ['tools/gate.d/50-common.sh', 'tools/lint/unknown.toml', 'tools/language_gaps/rustic.txt']:
    assert s['kept']([path]) is None, path
assert s['kept'](['tools/gate.d/50-excel-xll.sh']) == {'xll', 'excel', 'wasm'}
",
    );
}

#[test]
fn documentation_changes_keep_repository_checks() {
    // Given pages and text, when scoped, then they do not force the whole gate.
    check_selection(
        r"
for path in ['AGENTS.md', 'README.md', 'docs/methods/gpd.md', 'docs/worker-notes/review.md']:
    assert s['kept']([path]) == set(), path
    assert s['kept'](['php/functions.php', path]) == {'php'}, path
assert s['kept'](['docs/php.md']) == {'php'}
",
    );
}

#[test]
fn unknown_files_and_empty_changes_keep_the_whole_gate() {
    // Given an unrecognized path or no review base, when selected, then the whole gate runs.
    check_selection(
        r"
for paths in [[], ['unknown.file'], ['php/functions.php', 'unknown.file'], ['Cargo.toml'], ['tools/gate_scope.py']]:
    assert s['kept'](paths) is None, paths
assert s['changed_files']('') == []
assert s['changed_files']('not-a-commit') == []
",
    );
}
