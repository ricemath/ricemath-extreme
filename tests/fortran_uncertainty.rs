//! Fortran measured calls (fortran/): the generator, the Fortran test, the example and the page.
//!
//! Each test says which owner criterion it proves. A test that needs gfortran or the built
//! C library says so and returns when it is absent; the gate builds both first.

mod tool_present;
use std::path::{Path, PathBuf};
use std::process::Command;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn tool_exists(name: &str) -> bool {
    Command::new(name).arg("--version").output().is_ok()
}

fn library_dir() -> Option<PathBuf> {
    let dir = root().join("target/release");
    let found = ["so", "dylib", "a"]
        .iter()
        .any(|e| dir.join(format!("libricemath_extreme_capi.{e}")).is_file());
    found.then_some(dir)
}

/// Compile the module and one program, run it in fortran/, and return its stdout.
fn build_and_run(program: &str, name: &str) -> Option<String> {
    if !tool_exists("gfortran") {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: gfortran"
        );
        eprintln!("gfortran is absent: {name} skipped");
        return None;
    }
    let Some(lib) = library_dir() else {
        eprintln!("the C library is not built: {name} skipped");
        return None;
    };
    let out = root().join("target/fortran/rust_test").join(name);
    std::fs::create_dir_all(&out).unwrap();
    let exe = out.join(name);
    let build = Command::new("gfortran")
        .args(["-Wall", "-Werror", "-J"])
        .arg(&out)
        .arg("-o")
        .arg(&exe)
        .arg(root().join("fortran/src/ricemath_extreme.f90"))
        .arg(root().join(program))
        .arg(format!("-L{}", lib.display()))
        .arg("-lricemath_extreme_capi")
        .arg(format!("-Wl,-rpath,{}", lib.display()))
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "gfortran failed:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&exe)
        .current_dir(root().join("fortran"))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&run.stdout).into_owned();
    assert!(
        run.status.success(),
        "{name} failed:\n{text}\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    Some(text)
}

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(&root()).join(path)).unwrap()
}

/// Given the C header and the generator, when it is checked, then the module is current
/// and each in-scope procedure has a generic name with a measured specific procedure.
#[cfg(unix)]
#[test]
fn fortran_generator_is_current_and_generic() {
    if !tool_present("python3", "--version") {
        return;
    }
    let check = Command::new("python3")
        .args(["-I", "fortran/tools/gen.py", "--check"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    let module = read("fortran/src/ricemath_extreme.f90");
    for name in [
        "gev_pdf",
        "gpd_quantile",
        "gev_return_level",
        "gpd_return_level",
        "gpd_mean_excess",
    ] {
        assert!(module.contains(&format!(
            "interface {name}\n    module procedure {name}, {name}_measured"
        )));
        assert!(module.contains(&format!("rm_extreme_{name}_propagate")));
        assert!(module.contains(&format!("rm_extreme_{name}_f32_propagate")));
    }
    assert_eq!(
        module.matches("_measured(").count(),
        34,
        "one per procedure and kind"
    );
    let header = read("capi/include/ricemath_extreme.h");
    let names: Vec<_> = header
        .lines()
        .filter_map(|line| line.strip_prefix("int32_t rm_extreme_"))
        .filter_map(|line| line.split_once('(').map(|(name, _)| name))
        .collect();
    let page = read("fortran/README.md");
    let exclusions = page
        .split_once("<!-- BEGIN GENERATED number forms: fortran/tools/gen.py -->")
        .unwrap()
        .1
        .split_once("<!-- END GENERATED number forms -->")
        .unwrap()
        .0;
    assert!(exclusions.contains("the forms of this language come with its own task"));
    let mut count = 0;
    for name in &names {
        if ["_ratio", "_i64"].iter().any(|suffix| {
            name.strip_suffix(suffix)
                .is_some_and(|plain| names.contains(&plain))
        }) {
            count += 1;
            assert!(exclusions.contains(&format!("- `rm_extreme_{name}`\n")));
            assert!(!module.contains(&format!("bind(c, name='rm_extreme_{name}')")));
        }
    }
    assert!(
        count > 0,
        "the C header must exercise number form exclusions"
    );
    assert_eq!(exclusions.matches("- `rm_extreme_").count(), count);
}

/// Given an unpaired form or unknown C type, when generated, then it remains an error.
#[cfg(unix)]
#[test]
fn fortran_number_forms_keep_unknown_types_strict() {
    if !tool_present("python3", "--version") {
        return;
    }
    let check = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy; g = runpy.run_path('fortran/tools/gen.py'); \
             assert g['number_form']('gev_pdf_ratio', {'gev_pdf'}); \
             assert g['number_form']('gev_pdf_i64', {'gev_pdf'}); \
             assert not g['number_form']('unknown_ratio', {'gev_pdf'}); \
             assert not g['number_form']('gev_pdf_other', {'gev_pdf'}); \
             g['wrapper']('', 'unknown_ratio', [('unknown_type', 'x', False, False)])",
        ])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(!check.status.success());
    assert!(String::from_utf8_lossy(&check.stderr).contains("KeyError: 'unknown_type'"));
}

/// Plain compatibility, reference agreement, covariance, validation and limits: the Fortran
/// test checks them and prints one line when all pass.
#[test]
fn fortran_uncertain_program_passes() {
    if let Some(text) = build_and_run("fortran/test/uncertain.f90", "uncertain") {
        assert!(text.contains("uncertain: all checks passed"), "{text}");
    }
}

/// The example output is the one on the page, and the page shows plain usage first.
#[test]
fn fortran_page_orders_plain_before_uncertainty() {
    let page = read("fortran/README.md");
    let plain = page.find("## Example").unwrap();
    let section = page.find("## Uncertainty").unwrap();
    assert!(plain < section, "plain usage comes first");
    let tail = &page[section..];
    for needle in [
        "call gev_return_level(100.0_c_double",
        "call gev_return_level(measured(",
        "note_text(",
        "Plain calls do not change",
    ] {
        assert!(
            tail.contains(needle),
            "the uncertainty section lacks {needle}"
        );
    }
    let source = read("fortran/example/uncertainty.f90");
    assert!(
        tail.contains(&source),
        "the page shows the example as it is"
    );
    if let Some(text) = build_and_run("fortran/example/uncertainty.f90", "uncertainty") {
        assert!(
            tail.contains(text.trim_end()),
            "the page shows the output as it is:\n{text}"
        );
    }
}
