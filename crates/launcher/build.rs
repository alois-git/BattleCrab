//! Puts the icon into the Windows executable, for Explorer, the pinned taskbar entry and
//! Alt-Tab. The icon set with `ViewportBuilder::with_icon` only applies to the open window,
//! so both are needed.
//!
//! Rust has no resource compiler, so this uses LLVM's. The resource must be built for the
//! target machine: an arm64 resource cannot be linked into an x64 binary. Without a
//! resource compiler the build still succeeds, but the file has no icon.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Used when `LAUNCHER_CLIENT_URL` is set neither in the environment nor in `.env`.
/// Deliberately not a working URL: a release built without configuration should fail
/// loudly on the first request, not silently download from somewhere unintended.
const FALLBACK_CLIENT_URL: &str = "https://REPLACE-ME.invalid/";
const FALLBACK_SERVER_IP: &str = "127.0.0.1";

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");

    // Must run before the non-Windows early return below, or host builds and tests
    // would have no value for `env!` to read and would fail to compile.
    bake_in_config();

    // Target, not host: cross-compiling from macOS must still embed this.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let icon = manifest_dir.join("assets/icon.ico");
    if !icon.is_file() {
        warn("assets/icon.ico missing");
        return;
    }

    // `1` is the resource id. Windows shows the lowest-numbered ICON resource as the
    // application icon, so this must stay first if more are ever added.
    let rc_path = out_dir.join("icon.rc");
    let rc = format!(
        "1 ICON \"{}\"\n",
        icon.display().to_string().replace('\\', "\\\\")
    );
    std::fs::write(&rc_path, rc).expect("failed to write icon.rc");

    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let obj = out_dir.join("icon.o");

    // On Windows with MSVC, link.exe accepts the compiled `.res` directly. The LLVM
    // installer for Windows has `llvm-rc`, but not `llvm-windres` or `llvm-cvtres`.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let Some(rc_tool) = which(&["llvm-rc", "rc"]) else {
            warn("no llvm-rc or rc.exe found; install LLVM to embed the file icon");
            return;
        };
        let rc_name = file_name(&rc_path);
        if run_in(&out_dir, &rc_tool, &["-FO", "icon.res", &rc_name]) {
            println!(
                "cargo:rustc-link-arg-bins={}",
                out_dir.join("icon.res").display()
            );
        }
        return;
    }

    let built = match arch.as_str() {
        // `windres` names the machine with a BFD format string.
        "x86_64" => windres("pe-x86-64", &rc_path, &obj),
        "x86" => windres("pe-i386", &rc_path, &obj),
        // llvm-windres has no ARM64 BFD name ("Unsupported architecture in target
        // 'pe-aarch64'"), so ARM64 goes the two-step MSVC-style route instead.
        "aarch64" => rc_then_cvtres("ARM64", &rc_path, &out_dir, &obj),
        other => {
            warn(&format!(
                "no resource-compiler recipe for target arch '{other}'"
            ));
            false
        }
    };

    if built {
        // Linking the object is what puts the resource into the PE image.
        println!("cargo:rustc-link-arg-bins={}", obj.display());
    }
}

/// Puts the client URL and the server address into the binary.
///
/// They belong to the build, not to the user's settings. A saved setting from an old build
/// would otherwise win over the new address.
///
/// The values come from `.env` next to this file. An environment variable with the same
/// name wins over the file.
fn bake_in_config() {
    println!("cargo:rerun-if-changed=.env");
    let dotenv = read_dotenv();

    for (var, fallback) in [
        ("LAUNCHER_CLIENT_URL", FALLBACK_CLIENT_URL),
        ("LAUNCHER_SERVER_IP", FALLBACK_SERVER_IP),
    ] {
        println!("cargo:rerun-if-env-changed={var}");
        let value = std::env::var(var)
            .ok()
            .or_else(|| dotenv.get(var).cloned())
            .unwrap_or_else(|| fallback.to_string());
        let value = value.trim().to_string();
        if value.is_empty() {
            panic!("{var} is set but empty");
        }
        println!("cargo:rustc-env={var}={value}");
    }
}

/// Reads `KEY=VALUE` lines. Blank lines and `#` comments are skipped, and quotes around a
/// value are removed.
fn read_dotenv() -> std::collections::HashMap<String, String> {
    let path = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join(".env");
    let Ok(text) = std::fs::read_to_string(&path) else {
        println!(
            "cargo:warning=no .env at {}; using defaults",
            path.display()
        );
        return Default::default();
    };

    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(k, v)| {
            let v = v.trim();
            let v = v
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .unwrap_or(v);
            (k.trim().to_string(), v.to_string())
        })
        .collect()
}

/// GNU-style single step: `.rc` straight to a COFF object.
fn windres(bfd_target: &str, rc_path: &Path, obj: &Path) -> bool {
    let Some(tool) = which(&["llvm-windres", "windres", "x86_64-w64-mingw32-windres"]) else {
        warn("no windres found; install LLVM to embed the file icon");
        return false;
    };
    run(
        &tool,
        &[
            &format!("--target={bfd_target}"),
            "--input-format=rc",
            "--output-format=coff",
            &rc_path.display().to_string(),
            &obj.display().to_string(),
        ],
    )
}

/// Compiles `.rc` to `.res`, then to a COFF object for `machine`.
///
/// Both tools read `/Users/…/icon.res` as an option, because their options start with `/`.
/// They therefore run in `out_dir` with plain file names.
fn rc_then_cvtres(machine: &str, rc_path: &Path, out_dir: &Path, obj: &Path) -> bool {
    let (Some(rc_tool), Some(cvt)) = (which(&["llvm-rc"]), which(&["llvm-cvtres"])) else {
        warn("llvm-rc/llvm-cvtres not found; install LLVM to embed the file icon");
        return false;
    };
    let rc_name = file_name(rc_path);
    let obj_name = file_name(obj);
    run_in(out_dir, &rc_tool, &["-FO", "icon.res", &rc_name])
        && run_in(
            out_dir,
            &cvt,
            &[
                &format!("/machine:{machine}"),
                &format!("/out:{obj_name}"),
                "icon.res",
            ],
        )
}

fn file_name(path: &Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

fn run(tool: &str, args: &[&str]) -> bool {
    run_impl(Command::new(tool).args(args), tool)
}

fn run_in(dir: &Path, tool: &str, args: &[&str]) -> bool {
    run_impl(Command::new(tool).args(args).current_dir(dir), tool)
}

fn run_impl(cmd: &mut Command, tool: &str) -> bool {
    match cmd.status() {
        Ok(s) if s.success() => true,
        Ok(s) => {
            warn(&format!("{tool} failed ({s})"));
            false
        }
        Err(e) => {
            warn(&format!("could not run {tool} ({e})"));
            false
        }
    }
}

/// Homebrew keeps LLVM off `PATH` by default, so the well-known locations are tried
/// after the bare names.
fn which(names: &[&str]) -> Option<String> {
    // Homebrew on macOS, and the LLVM installer on Windows (which does not always
    // make it onto `PATH` for an already-open shell).
    const PREFIXES: &[&str] = &[
        "/opt/homebrew/opt/llvm/bin",
        "/usr/local/opt/llvm/bin",
        r"C:\Program Files\LLVM\bin",
    ];
    for name in names {
        if Command::new(name).arg("--version").output().is_ok() {
            return Some((*name).to_string());
        }
        for prefix in PREFIXES {
            // The build script runs on the host, so the host's suffix (`.exe` on
            // Windows) is the one the tool file carries.
            let path = Path::new(prefix).join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
            if path.is_file() {
                return Some(path.display().to_string());
            }
        }
    }
    None
}

fn warn(msg: &str) {
    println!("cargo:warning={msg}; building without a file icon");
}
