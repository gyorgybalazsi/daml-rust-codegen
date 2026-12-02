//! Finds the DAR the end-to-end test uploads, and checks that the checked-in
//! generated code was generated from it. `just e2e` builds the DAR and starts
//! the sandbox (`scripts/tasks.nu`).

use anyhow::{Context, Result, bail};
use std::fs::File;
use std::path::{Path, PathBuf};

/// The Daml project the test runs, `_daml/daml-e2e`.
pub fn project_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../_daml/daml-e2e")
}

/// The DAR `dpm build --all` writes in the project.
pub fn dar_path() -> PathBuf {
    project_dir().join("main/.daml/dist/daml-e2e-1.0.0.dar")
}

/// The package IDs of the packages in a DAR whose `.dalf` file name starts
/// with `<name>-<version>-`.
pub fn package_ids(dar: &Path, name_and_version: &str) -> Result<Vec<String>> {
    let file = File::open(dar).with_context(|| format!("opening {}", dar.display()))?;
    let archive =
        zip::ZipArchive::new(file).with_context(|| format!("reading {}", dar.display()))?;
    let prefix = format!("{name_and_version}-");
    let mut ids = Vec::new();
    for path in archive.file_names() {
        let path = path?;
        let file = path.rsplit('/').next().unwrap_or(&path);
        if let Some(id) = file
            .strip_prefix(&prefix)
            .and_then(|rest| rest.strip_suffix(".dalf"))
        {
            ids.push(id.to_string());
        }
    }
    Ok(ids)
}

/// Fails unless the DAR holds package `name_and_version` with the package ID
/// the generated code names, so the test never runs stale generated code.
pub fn check_generated_package_id(
    dar: &Path,
    name_and_version: &str,
    generated: &str,
) -> Result<()> {
    let ids = package_ids(dar, name_and_version)?;
    if ids.iter().any(|id| id == generated) {
        return Ok(());
    }
    bail!(
        "generated/e2e_structs.rs was generated from another build of {name_and_version}: \
         it names package {generated}, the DAR has {ids:?}. Run `cargo test` at the \
         repository root to regenerate it"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_package_ids_from_dalf_file_names() {
        let dar = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/fixtures/splice/splice-token-test-dummy-holding-0.0.6.dar");
        let ids = package_ids(&dar, "splice-token-test-dummy-holding-0.0.6").unwrap();
        assert_eq!(ids.len(), 1, "{ids:?}");
        assert_eq!(ids[0].len(), 64);
        assert!(
            check_generated_package_id(&dar, "splice-token-test-dummy-holding-0.0.6", &ids[0])
                .is_ok()
        );
        let err =
            check_generated_package_id(&dar, "splice-token-test-dummy-holding-0.0.6", "stale")
                .unwrap_err();
        assert!(err.to_string().contains("cargo test"), "{err}");
    }
}
