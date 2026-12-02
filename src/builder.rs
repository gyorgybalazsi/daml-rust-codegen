//! Running the codegen from a build script.
//!
//! ```no_run
//! // build.rs
//! fn main() {
//!     daml_rust_codegen::Codegen::new()
//!         .dar("daml/.daml/dist/my-model-1.0.0.dar")
//!         .build_script("daml_model.rs")
//!         .expect("generating Rust code from the DARs");
//! }
//! ```
//!
//! ```ignore
//! // src/lib.rs
//! include!(concat!(env!("OUT_DIR"), "/daml_model.rs"));
//! ```
//!
//! Generate every DAR the crate uses in one run: two runs that share a
//! dependency (the Daml standard library, a Splice API package) each get
//! their own copy of its types, and those copies are different Rust types.

use crate::codegen::record_struct::generate_rust_code_string;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// The DARs to generate code for, all into one file.
#[derive(Debug, Clone, Default)]
pub struct Codegen {
    dars: Vec<PathBuf>,
}

impl Codegen {
    pub fn new() -> Self {
        Codegen::default()
    }

    /// Adds a DAR. Its dependencies come along: code is generated for the
    /// serializable types of every package in it.
    pub fn dar(mut self, path: impl Into<PathBuf>) -> Self {
        self.dars.push(path.into());
        self
    }

    /// Adds several DARs.
    pub fn dars<P: Into<PathBuf>>(mut self, paths: impl IntoIterator<Item = P>) -> Self {
        self.dars.extend(paths.into_iter().map(Into::into));
        self
    }

    /// The generated Rust source.
    pub fn generate(&self) -> Result<String> {
        anyhow::ensure!(!self.dars.is_empty(), "no DAR given to generate code for");
        let paths: Vec<&str> = self
            .dars
            .iter()
            .map(|p| {
                p.to_str()
                    .with_context(|| format!("DAR path is not UTF-8: {}", p.display()))
            })
            .collect::<Result<_>>()?;
        generate_rust_code_string(&paths)
    }

    /// Writes the generated source to `path`.
    pub fn write_to(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        std::fs::write(path, self.generate()?)
            .with_context(|| format!("writing {}", path.display()))
    }

    /// For a build script: writes the generated source to `$OUT_DIR/<file_name>`
    /// and tells Cargo to run the script again when a DAR changes.
    pub fn build_script(&self, file_name: &str) -> Result<()> {
        for dar in &self.dars {
            println!("cargo:rerun-if-changed={}", dar.display());
        }
        let out_dir = std::env::var_os("OUT_DIR").context(
            "OUT_DIR is not set; build_script is for build scripts, use write_to elsewhere",
        )?;
        self.write_to(Path::new(&out_dir).join(file_name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOLDING: &str = "tests/fixtures/splice/splice-api-token-holding-v1-1.0.0.dar";

    #[test]
    fn generates_the_same_code_as_the_cli_function() {
        let code = Codegen::new().dar(HOLDING).generate().unwrap();
        assert_eq!(code, generate_rust_code_string(&[HOLDING]).unwrap());
        assert!(code.contains("pub enum Holding {}"));
    }

    #[test]
    fn no_dar_is_an_error() {
        let err = Codegen::new().generate().unwrap_err();
        assert!(err.to_string().contains("no DAR"), "{err}");
    }

    #[test]
    fn writes_into_out_dir() {
        let dir = std::env::temp_dir().join(format!("codegen-builder-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("model.rs");
        Codegen::new().dars([HOLDING]).write_to(&file).unwrap();
        assert!(
            std::fs::read_to_string(&file)
                .unwrap()
                .contains("HoldingView")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
