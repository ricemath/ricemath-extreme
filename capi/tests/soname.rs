//! Checks on Linux that the shared library names itself by its short name, not by a build folder.
#![cfg(target_os = "linux")]
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Unwraps a result, or stops the test with the failure and the step name.
// Test helper only: a failed step must stop the test, and this is the one place that panics.
#[allow(clippy::panic)]
fn must<T, E: core::fmt::Debug>(result: Result<T, E>, step: &str) -> T {
    match result {
        Ok(value) => value,
        Err(err) => panic!("{step}: {err:?}"),
    }
}

fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root().join("target"), PathBuf::from)
}

fn build_shared_library() -> PathBuf {
    let status = must(
        Command::new(env!("CARGO"))
            .current_dir(root())
            .args(["build", "--offline", "-p", "ricemath-extreme-capi"])
            .status(),
        "cargo runs",
    );
    assert!(status.success(), "cargo build of the C library failed");
    let lib = target_dir()
        .join("debug")
        .join("libricemath_extreme_capi.so");
    assert!(lib.is_file(), "missing {}", lib.display());
    lib
}

fn dynamic_section(path: &Path) -> String {
    let out = must(
        Command::new("readelf").arg("-d").arg(path).output(),
        "readelf runs",
    );
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn needed_entries(section: &str) -> Vec<String> {
    section
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split("Shared library: [").nth(1))
        .filter_map(|rest| rest.split(']').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    // Given a Linux build, when the library is read with readelf, then its SONAME is libricemath_extreme_capi.so.
    let lib = build_shared_library();
    let section = dynamic_section(&lib);
    let soname = section
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .and_then(|line| line.split("Library soname: [").nth(1))
        .and_then(|rest| rest.split(']').next())
        .unwrap_or_default();
    assert_eq!(soname, "libricemath_extreme_capi.so");
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    // Given a program linked with the full path of the library, when readelf lists its NEEDED entries, then only the short name appears.
    let lib = build_shared_library();
    let dir = target_dir().join("soname-test");
    must(std::fs::create_dir_all(&dir), "test folder");
    let source = dir.join("link_check.c");
    must(
        std::fs::write(&source, "int main(void) { return 0; }\n"),
        "write source",
    );
    let exe = dir.join("link_check");
    let status = must(
        Command::new("cc")
            .arg("-std=c99")
            .arg(&source)
            .arg("-Wl,--no-as-needed")
            .arg(&lib)
            .args(["-Wl,--as-needed", "-lm", "-ldl", "-lpthread", "-o"])
            .arg(&exe)
            .status(),
        "cc runs",
    );
    assert!(status.success(), "linking by full path failed");
    let needed = needed_entries(&dynamic_section(&exe));
    assert!(
        needed
            .iter()
            .any(|name| name == "libricemath_extreme_capi.so"),
        "NEEDED is {needed:?}"
    );
    for name in &needed {
        assert!(!name.contains('/'), "NEEDED entry has a path: {name}");
    }
}
