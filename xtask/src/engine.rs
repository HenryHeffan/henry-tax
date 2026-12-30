//! Builds the engine for the web app: the WebAssembly, and the TypeScript types that match it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::ROOT;

const OUTPUT: &str = "ui/src/engine/generated";

/// The engine that also fills in PDFs. It is much larger, so the app only loads it when asked.
const WITH_PDFS: &str = "ui/src/engine/generated/pdf";

pub fn build() -> Result<(), String> {
    web_assembly(OUTPUT, &[])?;
    web_assembly(WITH_PDFS, &["--features=pdf"])?;
    let types = read(cargo().args(["run", "--locked", "--quiet", "-p", "henry-tax-cli", "types"]))?;
    fs::write(Path::new(ROOT).join(OUTPUT).join("types.ts"), types)
        .map_err(|error| format!("types.ts: {error}"))
}

/// Both builds have the same name, so each must be copied out before the next.
fn web_assembly(output: &str, features: &[&str]) -> Result<(), String> {
    run(cargo()
        .args(["build", "--locked", "--release", "-p", "henry-tax-wasm"])
        .arg("--target=wasm32-unknown-unknown")
        .args(features))?;
    run(Command::new("wasm-bindgen")
        .args([
            "--target=web",
            "--remove-name-section",
            "--remove-producers-section",
        ])
        .arg("--out-dir")
        .arg(Path::new(ROOT).join(output))
        .arg(target_folder()?.join("wasm32-unknown-unknown/release/henry_tax_wasm.wasm")))?;

    // The page shows how much has arrived. A server that compresses the file doesn't say how large
    // the whole of it is.
    let output = Path::new(ROOT).join(output);
    let failed = |error| format!("{}: {error}", output.display());
    let size = fs::metadata(output.join("henry_tax_wasm_bg.wasm"))
        .map_err(failed)?
        .len();
    fs::write(
        output.join("size.ts"),
        format!("export const SIZE = {size};\n"),
    )
    .map_err(failed)
}

/// It can be moved with a setting or an environment variable, so cargo has to say.
fn target_folder() -> Result<PathBuf, String> {
    let about = read(cargo().args(["metadata", "--locked", "--no-deps", "--format-version=1"]))?;
    let folder = about
        .split_once(r#""target_directory":""#)
        .and_then(|(_, rest)| rest.split_once('"'));
    let (folder, _) = folder.ok_or("cargo didn't say where its target folder is")?;
    Ok(folder.replace(r"\\", r"\").into())
}

fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

fn run(command: &mut Command) -> Result<(), String> {
    read(command.stdout(Stdio::inherit())).map(|_| ())
}

fn read(command: &mut Command) -> Result<String, String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let output = command
        .current_dir(ROOT)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| format!("could not start {name}: {error}"))?;
    if !output.status.success() {
        return Err(format!("{name} failed"));
    }
    String::from_utf8(output.stdout).map_err(|error| error.to_string())
}
