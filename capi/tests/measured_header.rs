//! Checks the optional measured header: layouts, coexistence with the plain header, packaging.
use std::path::{Path, PathBuf};
use std::process::Command;

#[allow(dead_code)]
mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn scratch(name: &str) -> std::io::Result<PathBuf> {
    let dir = root().join("target").join("measured-header-tests");
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join(name))
}

#[cfg(unix)]
/// Compiles and runs `source` with `compiler` and `flags`; returns whether both steps succeed.
fn build_and_run(
    compiler: &str,
    flags: &[&str],
    name: &str,
    source: &str,
) -> std::io::Result<bool> {
    let ext = if compiler == "cc" { "c" } else { "cpp" };
    let src = scratch(&format!("{name}.{ext}"))?;
    let exe = scratch(name)?;
    std::fs::write(&src, source)?;
    let built = Command::new(compiler)
        .args(flags)
        .args(["-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg("-I")
        .arg(scratch("")?)
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .status()?
        .success();
    Ok(built && Command::new(&exe).status()?.success())
}

#[cfg(unix)]
const LAYOUT: &str = r#"
#include <stddef.h>
#include "ricemath_extreme_uncertain.h"
int main(void) {
    if (sizeof(rm_measured) != 2 * sizeof(double)) return 1;
    if (offsetof(rm_measured, value) != 0 || offsetof(rm_measured, std_dev) != sizeof(double)) return 2;
    if (sizeof(rm_measured_f32) != 2 * sizeof(float)) return 3;
    if (offsetof(rm_measured_f32, std_dev) != sizeof(float)) return 4;
    if (offsetof(rm_measured_out, note) != 2 * sizeof(double)) return 5;
    if (offsetof(rm_measured_out_f32, note) != 2 * sizeof(float)) return 6;
    if (sizeof(((rm_measured_out *)0)->note) != 4 || sizeof(((rm_measured_out_f32 *)0)->note) != 4) return 7;
    if (RM_EXTREME_INVALID_STD_DEV != 7 || RM_EXTREME_INVALID_STD_DEV == RM_EXTREME_UNKNOWN_ERROR) return 8;
    return 0;
}
"#;

#[cfg(unix)]
#[test]
fn frozen_measured_layouts() -> std::io::Result<()> {
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    // Given the four measured types, when a C99 program checks them, then sizes and offsets match.
    assert!(build_and_run("cc", &["-std=c99"], "layout", LAYOUT)?);
    Ok(())
}

#[cfg(unix)]
fn coexist(first: &str, second: &str) -> String {
    format!(
        "#include \"{first}\"\n#include \"{second}\"\n#include \"ricemath_extreme.h\"\n\
         int main(void) {{ rm_measured_out o = {{1.0, 2.0, 0}}; rm_measured_f32 f = {{1.0f, 0.5f}};\n\
         return (o.value == 1.0 && f.std_dev == 0.5f) ? 0 : 1; }}\n"
    )
}

#[cfg(unix)]
#[test]
fn shared_types_coexist_in_c_and_cpp() -> std::io::Result<()> {
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    if !tool_present("c++", "--version") {
        return Ok(());
    }
    // Given a second header with the same guarded types, when included in either order, then both compile.
    let other = "#ifndef RM_MEASURED_DEFINED\n#define RM_MEASURED_DEFINED\ntypedef struct { double value, std_dev; } rm_measured;\n#endif\n\
                 #ifndef RM_MEASURED_OUT_DEFINED\n#define RM_MEASURED_OUT_DEFINED\n#include <stdint.h>\ntypedef struct { double value, std_dev; int32_t note; } rm_measured_out;\n#endif\n";
    std::fs::write(scratch("other_library.h")?, other)?;
    for (compiler, flags) in [("cc", "-std=c99"), ("c++", "-std=c++11")] {
        for (index, (a, b)) in [
            ("ricemath_extreme_uncertain.h", "other_library.h"),
            ("other_library.h", "ricemath_extreme_uncertain.h"),
        ]
        .into_iter()
        .enumerate()
        {
            let name = format!("coexist_{}_{index}", compiler.len());
            assert!(
                build_and_run(compiler, &[flags], &name, &coexist(a, b))?,
                "{compiler} {a} {b}"
            );
        }
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn plain_header_does_not_show_measured_types() -> std::io::Result<()> {
    // Given only the plain header, when a program defines its own rm_measured, then it compiles.
    let plain = std::fs::read_to_string(root().join("capi/include/ricemath_extreme.h"))?;
    assert!(!plain.contains("rm_measured") && !plain.contains("note_text"));
    if !tool_present("cc", "--version") || !tool_present("python3", "--version") {
        return Ok(());
    }
    let source = "#include \"ricemath_extreme.h\"\ntypedef int rm_measured;\nint main(void) { rm_measured x = 0; return x; }\n";
    assert!(build_and_run("cc", &["-std=c99"], "plain_only", source)?);
    let generated = Command::new("python3")
        .args(["-I", "tools/gen_capi.py", "--check"])
        .current_dir(root())
        .status()?;
    assert!(generated.success());
    Ok(())
}

#[test]
fn optional_header_is_packaged_and_symbols_checked() -> std::io::Result<()> {
    // Given the workflow and gate, when read, then both headers ship and are read by the symbol check.
    let workflow = std::fs::read_to_string(root().join(".github/workflows/c-release.yml"))?;
    assert!(workflow.contains("ricemath_extreme_uncertain.h"));
    assert!(workflow.contains("grep -q \"include/$LIB_UNCERTAIN_HEADER\" listing.txt"));
    let gate = std::fs::read_to_string(root().join("tools/gate.sh"))?;
    assert!(
        gate.contains("capi/include/ricemath_extreme.h capi/include/ricemath_extreme_uncertain.h")
    );
    let header = std::fs::read_to_string(root().join("capi/include/ricemath_extreme_uncertain.h"))?;
    assert!(header.contains("const char *rm_extreme_note_text(int32_t note);"));
    Ok(())
}
