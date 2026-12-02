//! Compiles the Daml-LF archive protos checked in under `resources/protobuf`.
//!
//! The build reads only files in this repository: it downloads nothing and
//! writes nothing outside `OUT_DIR`, so it works offline, vendored and under
//! `cargo install`. `just update-protos` fetches the protos for the Canton
//! version in `daml-sdk-version` and records that version next to them.

use std::error;
use std::fs;
use std::path::{Path, PathBuf};

const PROTO_ROOT: &str = "resources/protobuf";
const PROTO_DIR: &str = "resources/protobuf/com/digitalasset/daml/lf/archive";
const PROTO_VERSION_FILE: &str = "resources/protobuf/daml-lf-version";
const SDK_VERSION_FILE: &str = "daml-sdk-version";

fn main() -> Result<(), Box<dyn error::Error>> {
    println!("cargo:rerun-if-changed={PROTO_ROOT}");
    println!("cargo:rerun-if-changed={SDK_VERSION_FILE}");
    warn_on_version_mismatch();

    let mut protos: Vec<PathBuf> = fs::read_dir(PROTO_DIR)?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "proto"))
        .collect();
    protos.sort();
    prost_build::compile_protos(&protos, &[PROTO_ROOT])?;
    Ok(())
}

/// The protos are fetched by hand, so `daml-sdk-version` can move ahead of
/// them. Say so rather than build against older protos silently.
fn warn_on_version_mismatch() {
    let read = |p: &str| fs::read_to_string(Path::new(p)).map(|s| s.trim().to_string());
    match (read(SDK_VERSION_FILE), read(PROTO_VERSION_FILE)) {
        (Ok(sdk), Ok(protos)) if sdk != protos => println!(
            "cargo:warning=daml-sdk-version is {sdk} but the Daml-LF protos are from {protos}; \
             run `just update-protos`"
        ),
        _ => {}
    }
}
