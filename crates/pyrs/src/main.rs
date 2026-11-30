//! `pyrs`: compile a Python 3 program to a native binary.
//!
//!   pyrs emit prog.py [-o prog.rs]     print/write the generated Rust
//!   pyrs build prog.py [-o prog]       generate + cargo build (release)
//!   pyrs run prog.py [-- args...]      build, then run
//!
//! Environment:
//!   PYRS_RT_PATH     use a local pyrs-rt checkout instead of the git dependency
//!   PYRS_TARGET_DIR  shared cargo target dir (default: CARGO_TARGET_DIR or ~/.cache/pyrs/target)
//!   PYRS_HOME        where generated projects live (default ~/.cache/pyrs)
//!   PYRS_PROFILE     cargo profile for generated code (default "release")

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const LOCKFILE: &str = include_str!("../../../Cargo.lock");
const RT_GIT: &str = "https://github.com/WeirdBrains/pyrs";

fn usage() -> ExitCode {
    eprintln!("usage: pyrs (emit|build|run) <file.py> [-o OUT] [-- ARGS...]");
    ExitCode::from(2)
}

fn home() -> PathBuf {
    if let Some(h) = std::env::var_os("PYRS_HOME") {
        return h.into();
    }
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("pyrs")
}

fn rt_dep() -> String {
    if let Some(p) = std::env::var_os("PYRS_RT_PATH") {
        return format!("{{ path = {:?} }}", PathBuf::from(p).display().to_string());
    }
    let local = Path::new(env!("CARGO_MANIFEST_DIR")).join("../pyrs-rt");
    if local.join("Cargo.toml").exists() {
        let p = local.canonicalize().unwrap_or(local);
        return format!("{{ path = {:?} }}", p.display().to_string());
    }
    format!("{{ git = {RT_GIT:?}, branch = \"main\" }}")
}

fn sanitize(stem: &str) -> String {
    let s: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    if s.starts_with(|c: char| c.is_ascii_digit()) || s.is_empty() {
        format!("py_{s}")
    } else {
        s
    }
}

fn transpile(file: &Path) -> Result<String, String> {
    let src = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let name = file
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    pyrs_transpile::transpile(&src, &name).map_err(|e| format!("{}:{e}", file.display()))
}

/// Generate a cargo project for `file` and build it. Returns the binary path.
fn build(file: &Path, out: Option<&Path>) -> Result<PathBuf, String> {
    let code = transpile(file)?;
    let stem = sanitize(&file.file_stem().unwrap_or_default().to_string_lossy());
    let proj = home().join("projects").join(&stem);
    std::fs::create_dir_all(proj.join("src")).map_err(|e| e.to_string())?;
    let manifest = format!(
        r#"[package]
name = "{stem}"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
pyrs-rt = {}

[workspace]

[patch.crates-io]
parking_lot_core = {{ git = "https://github.com/youknowone/parking_lot", branch = "rustpython" }}

[profile.dev.package.rustpython-vm]
opt-level = 3

[profile.release]
debug = false
"#,
        rt_dep()
    );
    write_if_changed(&proj.join("Cargo.toml"), &manifest)?;
    if !proj.join("Cargo.lock").exists() {
        std::fs::write(proj.join("Cargo.lock"), LOCKFILE).map_err(|e| e.to_string())?;
    }
    write_if_changed(&proj.join("src/main.rs"), &code)?;
    let target = std::env::var_os("PYRS_TARGET_DIR")
        .or_else(|| std::env::var_os("CARGO_TARGET_DIR"))
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join("target"));
    let profile = std::env::var("PYRS_PROFILE").unwrap_or_else(|_| "release".into());
    let status = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .arg("build")
        .arg("--quiet")
        .arg("--profile")
        .arg(&profile)
        .arg("--manifest-path")
        .arg(proj.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", &target)
        .status()
        .map_err(|e| format!("running cargo: {e}"))?;
    if !status.success() {
        return Err(format!("cargo build failed for {}", proj.display()));
    }
    let dir = if profile == "dev" {
        "debug"
    } else {
        profile.as_str()
    };
    let bin = target
        .join(dir)
        .join(format!("{stem}{}", std::env::consts::EXE_SUFFIX));
    match out {
        Some(o) => {
            std::fs::copy(&bin, o).map_err(|e| format!("copy to {}: {e}", o.display()))?;
            Ok(o.to_owned())
        }
        None => Ok(bin),
    }
}

fn write_if_changed(p: &Path, content: &str) -> Result<(), String> {
    if std::fs::read_to_string(p).ok().as_deref() == Some(content) {
        return Ok(());
    }
    std::fs::write(p, content).map_err(|e| format!("{}: {e}", p.display()))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        return usage();
    };
    let mut file = None;
    let mut out = None;
    let mut rest = vec![];
    let mut it = args[1..].iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" => out = it.next().map(PathBuf::from),
            "--" => {
                rest.extend(it.by_ref().cloned());
            }
            _ if file.is_none() => file = Some(PathBuf::from(a)),
            _ => rest.push(a.clone()),
        }
    }
    let Some(file) = file else { return usage() };
    let res = match cmd.as_str() {
        "emit" => transpile(&file).and_then(|code| match &out {
            Some(o) => std::fs::write(o, code).map_err(|e| e.to_string()),
            None => {
                print!("{code}");
                Ok(())
            }
        }),
        "build" => build(&file, out.as_deref()).map(|b| eprintln!("built {}", b.display())),
        "run" => match build(&file, out.as_deref()) {
            Ok(bin) => {
                let st = Command::new(&bin).args(&rest).status();
                return match st {
                    Ok(s) => ExitCode::from(s.code().unwrap_or(1) as u8),
                    Err(e) => {
                        eprintln!("pyrs: {e}");
                        ExitCode::from(1)
                    }
                };
            }
            Err(e) => Err(e),
        },
        _ => return usage(),
    };
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pyrs: {e}");
            ExitCode::from(1)
        }
    }
}
