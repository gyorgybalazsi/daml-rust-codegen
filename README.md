# daml-rust-codegen

Generates Rust types from Daml DAR packages: one struct per template and choice
record, plus the nested records, variants, enums, type aliases, and generic
types they use, laid out in modules that mirror the Daml packages and modules.

The generated code targets the Canton Ledger API v2 and uses two crates from
[canton-event-graph-syncer](https://github.com/gyorgybalazsi/canton-event-graph-syncer):
`ledger-api` (gRPC bindings) and `daml-type-rep` (Daml built-in types and the
`LapiAccess` / `ToCreateArguments` traits). Every generated type implements
`LapiAccess` (conversion to and from Ledger API values), and templates also
implement `ToCreateArguments`. The toolbox's `test` crate is a worked example
of using it.

Only serializable types are generated. Types from the Daml standard library
(tuples, `RelTime`, `Set`, `Either`, ...) are generated too when your types
use them.

This project was split out of canton-event-graph-syncer (formerly rust-canton-toolbox), with its history.

## Prerequisites

- Rust (the version is pinned in `rust-toolchain.toml`)
- **[protoc](https://protobuf.dev/installation/)**, used by the build script
- Network access on a clean build: `build.rs` downloads the Daml-LF protos for
  the Canton version in `daml-sdk-version` (currently 3.7.1) and compiles them
- **Daml SDK** with `dpm`, only to build the example DARs for the tests
- **[just](https://github.com/casey/just)** (optional)

## Usage

```
cargo run --release -- --dar path/to/model.dar -o model.rs
```

Pass `--dar` more than once to generate code for several DARs into one file
(`just codegen model.rs a.dar b.dar` does the same).

To use the output, add the crates it depends on to your project:

```toml
[dependencies]
ledger-api = { git = "https://github.com/gyorgybalazsi/canton-event-graph-syncer", tag = "v0.1.0" }
daml-type-rep = { git = "https://github.com/gyorgybalazsi/canton-event-graph-syncer", tag = "v0.1.0" }
serde = { version = "1", features = ["derive"] }
```

and include the file, for example with `include!("model.rs");` or by
copying it into `src/`.

## Example output

`generated/` holds the output for the two example Daml projects in `_daml/`
(`daml-ticketoffer` and `daml-nested-test`) and for two Splice token-standard
DARs in `tests/fixtures/splice/`, which use interfaces. The tests regenerate
these files, so a diff there after `just test` shows how a change affects the
output. The `generated-check` crate compiles all of them; CI fails if the
generated code doesn't build or is out of date.

## Tests

Most tests read the example DARs, so build them first:

```
just test          # builds the DARs with dpm, runs cargo test, compiles generated/
```

The Splice tests need no SDK: `cargo test splice`.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
