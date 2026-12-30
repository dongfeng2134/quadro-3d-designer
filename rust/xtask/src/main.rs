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
        Some("help") | Some("-h") | Some("--help") | None => {
            println!("Usage: cargo run --manifest-path ../xtask/Cargo.toml -- build");
            Ok(())
        }
        Some(other) => Err(format!("unknown command {other:?}; expected `build`")),
    }
}

fn build() -> Result<(), String> {
    let rust = workspace_root()?;
    let web = rust.join("quadro-web");
    let target = rust.join("target");
    let status = Command::new("cargo")
        .args([
            "build",
            "--manifest-path",
            &web.join("Cargo.toml").to_string_lossy(),
            "--target",
            "wasm32-unknown-unknown",
            "--release",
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
        .join("release")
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
    minify_web_loader(&dist)?;

    println!("Browser package: {}", dist.display());
    Ok(())
}

fn minify_web_loader(dist: &Path) -> Result<(), String> {
    let repo = workspace_root()?
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "cannot resolve repository root".to_owned())?;
    let esbuild = repo.join("node_modules/esbuild/bin/esbuild");
    if !esbuild.is_file() {
        return Err(format!(
            "missing {}; run `pnpm install` first",
            esbuild.display()
        ));
    }
    let source = dist.join("quadro_web.js");
    let bundle = dist.join("quadro_web.bundle.js");
    let status = Command::new("node")
        .arg(&esbuild)
        .arg(&source)
        .args([
            "--bundle",
            "--minify",
            "--format=esm",
            "--target=es2022",
            // wasm-bindgen 0.2.130 imports the same inline snippet twice and
            // emits both namespace imports under the same bundle key.
            "--log-override:duplicate-object-key=silent",
        ])
        .arg(format!("--outfile={}", bundle.display()))
        .status()
        .map_err(|error| format!("failed to start esbuild through node: {error}"))?;
    if !status.success() {
        return Err("esbuild failed to minify the wasm-bindgen loader".to_owned());
    }
    fs::remove_file(&source)
        .map_err(|error| format!("cannot replace {}: {error}", source.display()))?;
    fs::rename(&bundle, &source)
        .map_err(|error| format!("cannot install {}: {error}", source.display()))?;
    let snippets = dist.join("snippets");
    if snippets.exists() {
        fs::remove_dir_all(&snippets)
            .map_err(|error| format!("cannot remove {}: {error}", snippets.display()))?;
    }
    Ok(())
}

fn workspace_root() -> Result<PathBuf, String> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "cannot resolve rust/ directory".to_owned())
}
