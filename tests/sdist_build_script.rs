//! The source package is built by `tools/python/build_sdist.sh`: licence copies in python/ do not break it and no workflow job runs maturin sdist directly.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const LICENCES: [&str; 3] = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

/// Removes the copies that the test added to python/ (never a copy that was there before).
struct Copies {
    added: Vec<PathBuf>,
}

impl Drop for Copies {
    fn drop(&mut self) {
        for path in &self.added {
            let _ = fs::remove_file(path);
        }
    }
}

fn tar_members(archive: &Path) -> Vec<String> {
    let output = Command::new("tar")
        .arg("-tzf")
        .arg(archive)
        .output()
        .expect("tar lists the source package");
    assert!(output.status.success(), "tar -tzf failed");
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn script_builds_source_package_with_licence_copies_present_and_restores_them() {
    let root = Path::new(ROOT);
    let python = root.join("python");
    let mut copies = Copies { added: Vec::new() };
    for name in LICENCES {
        let target = python.join(name);
        if !target.exists() {
            fs::copy(root.join(name), &target).expect("copy licence file into python/");
            copies.added.push(target);
        }
    }

    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("sdist-script-out");
    let _ = fs::remove_dir_all(&out);
    let status = Command::new("bash")
        .arg(root.join("tools/python/build_sdist.sh"))
        .arg(&out)
        .env("CARGO_NET_OFFLINE", "true")
        .current_dir(root)
        .status()
        .expect("bash runs the build script");
    assert!(
        status.success(),
        "build_sdist.sh exits 0 with copies in python/"
    );

    let archives: Vec<PathBuf> = fs::read_dir(&out)
        .expect("output folder exists")
        .map(|entry| entry.expect("directory entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "gz"))
        .collect();
    assert_eq!(archives.len(), 1, "one source package in the output folder");

    let members = tar_members(&archives[0]);
    for name in LICENCES {
        let at_root = members
            .iter()
            .filter(|member| {
                let parts: Vec<&str> = member.trim_end_matches('/').split('/').collect();
                parts.len() == 2 && parts[1] == name
            })
            .count();
        assert_eq!(
            at_root, 1,
            "{name} appears once at the root of the source package"
        );
    }

    for name in LICENCES {
        let copy = python.join(name);
        assert!(
            copy.exists(),
            "{name} copy is back in python/ after the build"
        );
        let original = fs::read(root.join(name)).expect("root licence file");
        let restored = fs::read(&copy).expect("restored copy");
        assert_eq!(original, restored, "{name} in python/ equals the root file");
    }
    drop(copies);
}

#[test]
fn no_workflow_job_runs_maturin_sdist_directly() {
    let workflows = Path::new(ROOT).join(".github/workflows");
    let mut checked = 0;
    for entry in fs::read_dir(&workflows).expect("workflow folder") {
        let path = entry.expect("directory entry").path();
        if path.extension().is_none_or(|ext| ext != "yml") {
            continue;
        }
        checked += 1;
        let text = fs::read_to_string(&path).expect("workflow file");
        for line in text.lines() {
            assert!(
                !line.contains("maturin sdist"),
                "{} runs maturin sdist directly: {line}",
                path.display()
            );
        }
    }
    assert!(checked > 0, "workflow files were read");

    let wheels = fs::read_to_string(workflows.join("wheels.yml")).expect("wheels.yml");
    let mut in_sdist = false;
    let mut block = String::new();
    for line in wheels.lines() {
        if line == "  sdist:" {
            in_sdist = true;
            continue;
        }
        if in_sdist && line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':') {
            break;
        }
        if in_sdist {
            block.push_str(line);
            block.push('\n');
        }
    }
    assert!(
        block.contains("tools/python/build_sdist.sh"),
        "sdist job calls the build script"
    );
    assert!(
        !block.contains("cp LICENSE"),
        "sdist job copies no licence file before the build"
    );
    assert!(
        !block.contains("cp NOTICE"),
        "sdist job copies no NOTICE before the build"
    );
}

fn wheel_workflow_has_licence_guards(workflow: &str) -> bool {
    let lines: Vec<&str> = workflow.lines().collect();
    let builds: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| line.contains("maturin build").then_some(index))
        .collect();
    if builds.is_empty() {
        return false;
    }
    for index in builds {
        let start = (0..=index).rev().find(|&at| {
            lines[at].starts_with("      - name: Build") || lines[at].contains("cat > \"$script\"")
        });
        let end = ((index + 1)..lines.len())
            .find(|&at| lines[at].starts_with("      - "))
            .unwrap_or(lines.len());
        let Some(start) = start else { return false };
        if !lines[start..end]
            .iter()
            .any(|line| line.contains("tools/python/stage_licences.sh"))
        {
            return false;
        }
    }
    let checks = workflow
        .matches("tools/python/check_wheel_licences.py")
        .count();
    if checks != 3 {
        return false;
    }
    let Some((wheel_job, rest)) = workflow.split_once("  sdist:") else {
        return false;
    };
    let Some((_, free_threaded)) = rest.split_once("  freethreaded:") else {
        return false;
    };
    let Some((free_threaded, _)) = free_threaded.split_once("  publish:") else {
        return false;
    };
    wheel_job.find("tools/python/check_wheel_licences.py")
        < wheel_job.find("actions/upload-artifact@")
        && free_threaded.find("tools/python/check_wheel_licences.py")
            < free_threaded.find("actions/upload-artifact@")
}

#[test]
fn wheel_workflow_stages_and_checks_licences_before_upload() {
    let path = Path::new(ROOT).join(".github/workflows/wheels.yml");
    let workflow = fs::read_to_string(path).expect("wheels.yml");
    assert!(wheel_workflow_has_licence_guards(&workflow));

    let changed = workflow.replacen("bash tools/python/stage_licences.sh", "true", 1);
    assert!(
        !wheel_workflow_has_licence_guards(&changed),
        "a workflow copy missing the staging call must be refused"
    );
    let changed = workflow.replacen("tools/python/check_wheel_licences.py", "true", 1);
    assert!(
        !wheel_workflow_has_licence_guards(&changed),
        "a workflow copy missing a wheel check must be refused"
    );
}
