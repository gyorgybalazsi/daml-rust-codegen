# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- `Codegen`, a library entry point for build scripts:
  `Codegen::new().dar(path).build_script("model.rs")` writes to `OUT_DIR` and
  reruns when a DAR changes; `generate` and `write_to` serve other callers.
  The command-line tool is behind the default `cli` feature, so a build
  dependency with `default-features = false` doesn't pull in `clap`.
- `just codegen-project <dir> <output>` (Nushell) builds a Daml project with
  `dpm` and generates code for all its DARs in one run.
- README: `cargo install` instructions, and why all DARs a crate uses belong
  in one run (shared packages generated twice are distinct Rust types).
- Submitting commands with typed results. `Template::create`,
  `Template::create_and_exercise` and `ContractId::exercise` return an
  `Update<R>` whose `result(&tx)` decodes the new contract ID or the choice's
  result as `R`, by matching the command to its root event (checked by
  template, contract ID and choice, so a wrong transaction is an error, not a
  wrong value). Before, the result type was only a phantom on `Choice`, and
  callers searched the events by choice name, which picks the wrong event
  when a transaction exercises the same choice twice.
- `Submission`, a builder for the Ledger API's `Commands` (random command ID,
  `act_as`, `read_as`, disclosed contracts, synchronizer, package preference,
  deduplication) that hands back a `Pending<R>` per update, and builds the
  `SubmitAndWaitForTransactionRequest` with a transaction format under which
  every result is visible.
- `Template::created_in`, `Template::archived_in` and `Interface::created_in`
  read a transaction's contracts; `created_events`, `archived_contracts` and
  `root_events` are the untyped versions.
- `disclosed_contract(&CreatedEvent)` builds a `DisclosedContract`, failing
  with `DecodeError::MissingCreatedEventBlob` when the filter didn't ask for
  blobs.
- The `client` feature: `LedgerClient` connects (TLS for `https`), sends a
  bearer token, submits a `Submission`, reads active contracts, uploads DARs
  and allocates parties.
- `Template::try_from_created_event` and `Interface::try_from_created_event`
  return a `DecodeError` that says why an event didn't decode (another
  template, no create arguments, missing or failed interface view, or a
  payload from a newer package version that the generated type can't read).
- Template, choice and interface API, built on the new `daml-codegen-runtime`
  crate in this repository:
  - Templates get `TYPE_ID`, `create_command`, `create_and_exercise`,
    `cumulative_filter` and `from_created_event` (via the `Template` trait).
  - Each choice is a typed constant, `Template::CHOICE_<Name>:
    Choice<Template, Arg, Result>`, usable with `ContractId::exercise`.
  - Interfaces are generated as uninhabited types implementing `Interface`:
    interface ID, view type, choices, an interface filter, and decoding the
    view from a `CreatedEvent`. Templates implement `Implements<I>` for their
    interfaces, which makes `ContractId::to_interface` type-checked.
- Typed contract IDs: Daml's `ContractId t` is now
  `daml_codegen_runtime::ContractId<T>` instead of `DamlContractId`. This
  changes the generated field types.

### Fixed
- Numeric fields decode exactly: the generated code now uses `daml-type-rep`
  0.2.1, which no longer goes through `f64` (users should depend on
  `ledger-api` and `daml-type-rep` at `tag = "v0.2.1"`).
- When the DARs contain several versions of a package, the newest version is
  generated (its fields, choices and package ID), with a warning. Before, the
  version with the smallest package ID won. Commands use the package name
  (`#name`) by default; `TypeId::identifier_with_package_id` pins the newest
  version, which participants must have vetted.
- Generated code writes `Option`, `Some`, `None`, `Box` and `vec!` with full
  paths, so a Daml type named `Option` or `Box` no longer breaks the build.
- An interface view is matched by exact package ID first, and by module and
  name only when exactly one view matches; several name-only matches are
  reported as `DecodeError::AmbiguousView`. Views carry no package name, so a
  lone same-named view from an unrelated package is still accepted.
- Templates and interfaces the generator can't resolve are reported with a
  warning instead of being dropped silently.
- Generated code now compiles for real-world DARs such as the Splice token
  standard. Before, records nested in `List`, `Optional` or maps, and any type
  holding a data-carrying variant, failed to build.
- DARs that bundle the SDK 3.5 `daml-prim` package no longer fail to decode
  with "recursion limit reached".
- References to types in other packages are resolved through the package
  import table that Daml-LF 2.3 packages use. Before, they pointed into the
  current package.
- Standard-library types that user types refer to (`RelTime`, tuples, `Set`,
  `Either`, ...) are now generated instead of being dangling references.
- Only serializable types are generated, and type synonyms whose target can't
  be expressed (such as anonymous structs) are skipped.

### Changed
- `ContractId::exercise` and `Template::create_and_exercise` return an
  `Update<R>` instead of the bare command; the bare commands are
  `exercise_command` and `create_and_exercise_command`.
- Generated code names only `daml-codegen-runtime`: paths are
  `::daml_codegen_runtime::ledger_api`, `::daml_codegen_runtime::daml_type_rep`
  and `::daml_codegen_runtime::serde` (with `#[serde(crate = ...)]`), and the
  runtime now re-exports `serde`. Users add one dependency instead of four,
  and the git tags of `ledger-api` and `daml-type-rep` can no longer drift from
  the runtime's. `generated-check` now depends on the runtime alone, which
  proves it.
- The generator now writes the `LapiAccess`, `ToCreateArguments` and
  `DamlValue` impls itself instead of using the `derive-lapi-access` macros, so
  the generated code no longer depends on that crate. The impls use the Daml
  field and constructor names as labels, decode records by position when the
  ledger sends no labels, and support generic types and data-carrying
  variants. A missing `Optional` field decodes as `None`.
- Generated types also derive `PartialEq`, `Eq`, `PartialOrd` and `Ord`, so
  they can be map keys.
- Output order is deterministic.
- CI builds the example DARs with dpm, runs the tests, checks that
  `generated/` is up to date and compiles it (the new `generated-check`
  crate). Two Splice DARs are checked in as fixtures that need no SDK.

### Changed
- CI installs the Rust toolchain from `rust-toolchain.toml` instead of a
  separately pinned action, and Dependabot now opens a PR when a new Rust
  stable ships. Dependabot no longer proposes bumps to the
  canton-event-graph-syncer crates, which follow its release tags.

## [0.1.0] - 2026-11-23

The first release of daml-rust-codegen as a standalone crate. It generates Rust
types from Daml DAR packages for use with the Canton Ledger API v2.

### Added
- Standalone `daml-rust-codegen` crate and CLI
  (`cargo run --release -- --dar model.dar -o model.rs`), split out of
  rust-canton-toolbox (now canton-event-graph-syncer) with its history. It has
  its own README, justfile, CI workflow and `Cargo.lock`.
- Generates one struct per template and choice record, plus the nested records,
  variants, enums, type aliases and generic types they use, in modules that
  mirror the Daml packages and modules. Several DARs can go into one file.
- `ledger-api` and `daml-type-rep` come as git dependencies from
  canton-event-graph-syncer.

### Changed
- Daml examples and the Daml-LF protos moved to SDK / Canton 3.7.1.
- `ledger-api` and `daml-type-rep` are pinned to canton-event-graph-syncer's
  `v0.1.0` tag (tonic 0.14). They were on commit 170bbdb, from before tonic
  0.14. The README's example uses the same tag.
- Updated prost, prost-build and prost-types to 0.14, zip to 9.6, syn to 3 and
  prettyplease to 0.3. A DAR entry whose name can't be read now fails with an
  error naming the entry.

### Security
- Added `SECURITY.md`: report vulnerabilities privately through GitHub.
- The CI workflow's token is limited to `contents: read`.
- Dependabot opens weekly grouped updates for Cargo and GitHub Actions (but
  not for the pinned Rust toolchain action).

[Unreleased]: https://github.com/gyorgybalazsi/daml-rust-codegen/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/gyorgybalazsi/daml-rust-codegen/releases/tag/v0.1.0
