//! Workflow programs: each `LIB_` name that is used is defined, each job that calls `cpanm` or
//! `pytest` installs it in an earlier step, and each job with `javac`, `java` or `mvn` has the
//! setup-java step. The test reads the files at run time; without the folder it passes.

use std::path::PathBuf;

fn workflows() -> Option<Vec<(String, String)>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        eprintln!("SKIP: no .github/workflows folder here");
        return None;
    };
    let mut out = Vec::new();
    for entry in entries {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((
                name,
                std::fs::read_to_string(&path).expect("workflow reads"),
            ));
        }
    }
    out.sort();
    Some(out)
}

/// Names that start with `LIB_` in `text`.
fn lib_names(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut names = Vec::new();
    let mut i = 0;
    while let Some(at) = text[i..].find("LIB_") {
        let start = i + at;
        let mut end = start + 4;
        while end < bytes.len()
            && (bytes[end].is_ascii_uppercase()
                || bytes[end].is_ascii_digit()
                || bytes[end] == b'_')
        {
            end += 1;
        }
        names.push(text[start..end].to_string());
        i = end;
    }
    names
}

/// Problems with undefined `LIB_` names in one workflow text.
fn undefined_lib(text: &str) -> Vec<String> {
    let defined: Vec<String> = text
        .lines()
        .filter_map(|l| {
            let t = l.trim_start();
            let name = t.split(':').next()?;
            (t.starts_with("LIB_") && t[name.len()..].starts_with(':')).then(|| name.to_string())
        })
        .collect();
    let mut bad: Vec<String> = lib_names(text)
        .into_iter()
        .filter(|n| !defined.contains(n))
        .collect();
    bad.sort();
    bad.dedup();
    bad
}

/// Job bodies: (job name, text) for the keys of `jobs:` at two spaces of indent.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if !line.starts_with(' ') && !line.is_empty() {
            in_jobs = false;
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

/// Problems with programs of one job.
fn job_problems(job: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let lines: Vec<&str> = job.lines().filter(|l| !is_comment(l)).collect();
    let first = |pred: &dyn Fn(&str) -> bool| lines.iter().position(|l| pred(l));
    let words = |l: &str, w: &str| {
        l.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_' || c == '.'))
            .any(|x| x == w)
    };
    if let Some(call) =
        first(&|l| words(l, "cpanm") && !l.contains("cpanminus") && !l.contains("name:"))
    {
        let install = first(&|l| l.contains("install -y cpanminus"));
        if install.is_none_or(|i| i >= call) {
            bad.push("cpanm is not installed in an earlier step".to_string());
        }
        let env = first(&|l| l.contains("PERL5LIB=") && l.contains("GITHUB_ENV"));
        if env.is_none_or(|i| i >= call) {
            bad.push("cpanm without PERL5LIB in GITHUB_ENV".to_string());
        }
    }
    if let Some(call) = first(&|l| l.contains("-m pytest") || l.trim_start().starts_with("pytest "))
    {
        let install = first(&|l| l.contains("pip install") && l.contains("pytest"));
        if install.is_none_or(|i| i >= call) {
            bad.push("pytest is not installed in an earlier step".to_string());
        }
    }
    let java = first(&|l| {
        let t = l.trim_start();
        t.starts_with("mvn ") || t.starts_with("javac ") || t.starts_with("java ")
    });
    if let Some(call) = java {
        let setup = first(&|l| l.contains("actions/setup-java@"));
        if setup.is_none_or(|i| i >= call) {
            bad.push("java program without an earlier setup-java step".to_string());
        }
    }
    bad
}

#[test]
fn every_lib_name_that_is_used_is_defined() {
    let Some(files) = workflows() else { return };
    for (name, text) in &files {
        let bad = undefined_lib(text);
        assert!(bad.is_empty(), "{name}: undefined names {bad:?}");
    }
}

#[test]
fn undefined_lib_name_is_found_and_named() {
    let text = "env:\n  LIB_A: 1\njobs:\n  x:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib(text), vec!["LIB_B".to_string()]);
}

#[test]
fn every_program_a_job_calls_is_installed_in_that_job() {
    let Some(files) = workflows() else { return };
    for (name, text) in &files {
        for (job, body) in jobs(text) {
            let bad = job_problems(&body);
            assert!(bad.is_empty(), "{name} job {job}: {bad:?}");
        }
    }
}

#[test]
fn job_check_finds_missing_installs() {
    let bad = job_problems(
        "    steps:\n      - run: |\n          cpanm --notest X\n          python -m pytest -q\n          mvn package\n",
    );
    assert_eq!(bad.len(), 4, "{bad:?}");
}
