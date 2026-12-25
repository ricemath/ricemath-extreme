//! Builds `capi/tests/uncertain.c` as C99 against the static library and runs it.
use std::path::{Path, PathBuf};
use std::process::Command;

#[allow(dead_code)]
mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(all(unix, not(target_env = "musl")))]
/// The directory of the static library that matches this test build's profile.
fn library_dir() -> std::io::Result<PathBuf> {
    let release = !cfg!(debug_assertions);
    let dir = root()
        .join("target")
        .join(if release { "release" } else { "debug" });
    let mut build = Command::new("cargo");
    build.args([
        "build",
        "--offline",
        "--locked",
        "-p",
        "ricemath-extreme-capi",
    ]);
    if release {
        build.arg("--release");
    }
    assert!(build.current_dir(root()).status()?.success());
    Ok(dir)
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_replays_the_reference_and_the_edge_cases() -> std::io::Result<()> {
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    // Given the static library, when the C99 program replays the reference file, then it exits 0.
    let dir = library_dir()?;
    let exe = dir.join("uncertain_c_test");
    let built = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(root().join("capi/tests/uncertain.c"))
        .arg(dir.join("libricemath_extreme_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .status()?;
    assert!(built.success());
    let run = Command::new(&exe)
        .arg(root().join("tests/data/uncertain_reference.tsv"))
        .output()?;
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "{text}");
    assert!(text.contains("uncertain C test passed"), "{text}");
    Ok(())
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn four_c99_threads_match_the_serial_calls() -> std::io::Result<()> {
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    // Given four C99 threads with valid, warning, error and propagation cases, when they repeat the calls, then each equals its serial result.
    let dir = library_dir()?;
    let exe = dir.join("threads_c_test");
    let built = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(root().join("capi/tests/threads.c"))
        .arg(dir.join("libricemath_extreme_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .status()?;
    assert!(built.success());
    let run = Command::new(&exe).output()?;
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "{text}");
    assert!(text.contains("threads test passed"), "{text}");
    Ok(())
}

#[cfg(unix)]
#[test]
fn generated_files_are_current() -> std::io::Result<()> {
    if !tool_present("python3", "--version") {
        return Ok(());
    }
    // Given the table in the generator, when it runs with --check, then header and invocations match.
    let status = Command::new("python3")
        .args(["-I", "tools/gen_capi_uncertain.py", "--check"])
        .current_dir(root())
        .status()?;
    assert!(status.success());
    Ok(())
}
