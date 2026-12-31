use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{self, Command},
};

fn main() {
    if let Err(error) = run() {
        eprintln!("quadro-xtask: {error}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let command = env::args().nth(1);
    match command.as_deref() {
        Some("build") => build(),
        Some("test") => test(),
        Some("test-functional") => test_functional(),
        Some("help") | Some("-h") | Some("--help") | None => {
            println!(
                "Usage: cargo run --manifest-path ../xtask/Cargo.toml -- <build|test|test-functional>"
            );
            Ok(())
        }
        Some(other) => Err(format!(
            "unknown command {other:?}; expected `build`, `test` or `test-functional`"
        )),
    }
}

fn build() -> Result<(), String> {
    let rust = workspace_root()?;
    let web = rust.join("quadro-web");
    let target = rust.join("target");
    let status = Command::new("cargo")
        .args([
            "build",
            "--locked",
            "--manifest-path",
            &web.join("Cargo.toml").to_string_lossy(),
            "--target",
            "wasm32-unknown-unknown",
            "--profile",
            "web",
            "--target-dir",
            &target.to_string_lossy(),
        ])
        .status()
        .map_err(|error| format!("failed to start cargo: {error}"))?;
    if !status.success() {
        return Err("Cargo WASM build failed".to_owned());
    }

    let dist = web.join("dist");
    if dist.exists() {
        fs::remove_dir_all(&dist)
            .map_err(|error| format!("cannot clean {}: {error}", dist.display()))?;
    }
    fs::create_dir_all(&dist)
        .map_err(|error| format!("cannot create {}: {error}", dist.display()))?;

    let wasm = target
        .join("wasm32-unknown-unknown")
        .join("web")
        .join("quadro_web.wasm");
    let status = Command::new("wasm-bindgen")
        .arg("--target")
        .arg("web")
        .arg("--out-dir")
        .arg(&dist)
        .arg("--no-typescript")
        .arg("--remove-name-section")
        .arg("--remove-producers-section")
        .arg(&wasm)
        .status()
        .map_err(|error| format!("failed to start wasm-bindgen: {error}"))?;
    if !status.success() {
        return Err("wasm-bindgen failed".to_owned());
    }
    fs::copy(web.join("index.html"), dist.join("index.html"))
        .map_err(|error| format!("cannot copy index.html: {error}"))?;
    fs::copy(web.join("assets/favicon.svg"), dist.join("favicon.svg"))
        .map_err(|error| format!("cannot copy favicon.svg: {error}"))?;

    println!("Browser package: {}", dist.display());
    Ok(())
}

fn test() -> Result<(), String> {
    for crate_name in [
        "quadro-core",
        "quadro-domain",
        "quadro-engine",
        "quadro-web",
        "quadro-cli",
        "quadro-ui-tests",
        "xtask",
    ] {
        run_process(
            "cargo",
            &[
                "fmt",
                "--manifest-path",
                &format!("{crate_name}/Cargo.toml"),
                "--",
                "--check",
            ],
        )?;
    }
    run_process(
        "cargo",
        &[
            "clippy",
            "--locked",
            "--manifest-path",
            "quadro-web/Cargo.toml",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    run_process(
        "cargo",
        &[
            "clippy",
            "--locked",
            "--manifest-path",
            "quadro-web/Cargo.toml",
            "--target",
            "wasm32-unknown-unknown",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    for crate_name in [
        "quadro-core",
        "quadro-domain",
        "quadro-engine",
        "quadro-cli",
        "quadro-ui-tests",
        "xtask",
    ] {
        run_process(
            "cargo",
            &[
                "clippy",
                "--locked",
                "--manifest-path",
                &format!("{crate_name}/Cargo.toml"),
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
        )?;
    }
    for crate_name in [
        "quadro-core",
        "quadro-domain",
        "quadro-engine",
        "quadro-cli",
        "xtask",
    ] {
        run_process(
            "cargo",
            &[
                "test",
                "--locked",
                "--manifest-path",
                &format!("{crate_name}/Cargo.toml"),
            ],
        )?;
    }
    run_process(
        "cargo",
        &[
            "test",
            "--locked",
            "--manifest-path",
            "quadro-web/Cargo.toml",
            "--lib",
        ],
    )?;
    test_functional()
}

fn test_functional() -> Result<(), String> {
    build()?;
    run_process(
        "cargo",
        &[
            "run",
            "--locked",
            "--manifest-path",
            "quadro-ui-tests/Cargo.toml",
            "--",
            "functional",
        ],
    )?;
    Ok(())
}

fn run_process(command: &str, args: &[&str]) -> Result<(), String> {
    println!("[quadro-xtask] {command} {}", args.join(" "));
    let root = workspace_root()?;
    let status = Command::new(command)
        .args(args)
        .current_dir(root)
        .status()
        .map_err(|error| format!("failed to start {command}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{command} {} failed", args.join(" ")))
    }
}

fn workspace_root() -> Result<PathBuf, String> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "cannot resolve rust/ directory".to_owned())
}
