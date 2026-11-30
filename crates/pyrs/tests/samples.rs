//! Differential test: every `tests/samples/*.py` is run under CPython and
//! compiled with pyrs; stdout, exit code and the last stderr line must match.
//!
//! PYRS_PYTHON overrides the CPython binary (default `python3`).
//! PYRS_TARGET_DIR is honoured (shared cache for the generated programs);
//! by default a dir under CARGO_TARGET_TMPDIR is used.
//! PYRS_SAMPLES=name1,name2 restricts the run.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn last_line(b: &[u8]) -> String {
    String::from_utf8_lossy(b)
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .to_owned()
}

fn run(cmd: &mut Command) -> Output {
    cmd.output()
        .unwrap_or_else(|e| panic!("failed to run {cmd:?}: {e}"))
}

#[test]
fn samples_match_cpython() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let samples_dir = root.join("tests/samples");
    let python = std::env::var("PYRS_PYTHON").unwrap_or_else(|_| "python3".into());
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let target = std::env::var_os("PYRS_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| tmp.join("pyrs-samples-target"));
    let home = tmp.join("pyrs-home");
    let only: Option<Vec<String>> = std::env::var("PYRS_SAMPLES")
        .ok()
        .map(|s| s.split(',').map(str::to_owned).collect());

    let mut files: Vec<PathBuf> = std::fs::read_dir(&samples_dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "py"))
        .filter(|p| {
            only.as_ref().is_none_or(|o| {
                o.iter().any(|n| {
                    p.file_stem()
                        .unwrap()
                        .to_string_lossy()
                        .contains(n.as_str())
                })
            })
        })
        .collect();
    files.sort();
    assert!(
        !files.is_empty(),
        "no samples found in {}",
        samples_dir.display()
    );

    let mut failures = vec![];
    for f in &files {
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        let bin = tmp.join(format!(
            "sample-{}",
            f.file_stem().unwrap().to_string_lossy()
        ));
        let build = run(Command::new(env!("CARGO_BIN_EXE_pyrs"))
            .arg("build")
            .arg(f)
            .arg("-o")
            .arg(&bin)
            .env("PYRS_HOME", &home)
            .env("PYRS_TARGET_DIR", &target));
        if !build.status.success() {
            failures.push(format!(
                "{name}: pyrs build failed\n{}",
                String::from_utf8_lossy(&build.stderr)
            ));
            continue;
        }
        let cpy = run(Command::new(&python).arg(f).current_dir(&samples_dir));
        let ours = run(Command::new(&bin).current_dir(&samples_dir));
        let mut problems = vec![];
        if cpy.stdout != ours.stdout {
            let a = String::from_utf8_lossy(&cpy.stdout);
            let b = String::from_utf8_lossy(&ours.stdout);
            let mut d = String::from("stdout differs (CPython | pyrs):\n");
            let (al, bl): (Vec<_>, Vec<_>) = (a.lines().collect(), b.lines().collect());
            for k in 0..al.len().max(bl.len()) {
                let (x, y) = (
                    al.get(k).copied().unwrap_or("<none>"),
                    bl.get(k).copied().unwrap_or("<none>"),
                );
                let mark = if x == y { " " } else { "!" };
                d.push_str(&format!("{mark} {x}\n  {y}\n"));
            }
            problems.push(d);
        }
        if cpy.status.code() != ours.status.code() {
            problems.push(format!(
                "exit code: CPython {:?}, pyrs {:?}",
                cpy.status.code(),
                ours.status.code()
            ));
        }
        if !cpy.status.success() {
            let (a, b) = (last_line(&cpy.stderr), last_line(&ours.stderr));
            if a != b {
                problems.push(format!("last stderr line: CPython {a:?}, pyrs {b:?}"));
            }
        }
        if problems.is_empty() {
            eprintln!("ok   {name}");
        } else {
            eprintln!("FAIL {name}");
            failures.push(format!("{name}:\n{}", problems.join("\n")));
        }
    }
    if !failures.is_empty() {
        panic!(
            "{} of {} samples differ from CPython:\n\n{}",
            failures.len(),
            files.len(),
            failures.join("\n\n")
        );
    }
}
