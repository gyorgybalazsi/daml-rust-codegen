# daml-rust-codegen

Generates Rust types from Daml DAR packages: one struct per template and choice
record, plus the nested records, variants, enums, type aliases, and generic
types they use, laid out in modules that mirror the Daml packages and modules.

The generated code targets the Canton Ledger API v2. It uses two crates from
[canton-event-graph-syncer](https://github.com/gyorgybalazsi/canton-event-graph-syncer),
`ledger-api` (gRPC bindings) and `daml-type-rep` (Daml built-in types and the
`LapiAccess` / `ToCreateArguments` traits), plus this repository's
`daml-codegen-runtime` crate (typed contract IDs, template and interface IDs,
choices). Every generated type implements `LapiAccess` (conversion to and from
Ledger API values).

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
ledger-api = { git = "https://github.com/gyorgybalazsi/canton-event-graph-syncer", tag = "v0.2.1" }
daml-type-rep = { git = "https://github.com/gyorgybalazsi/canton-event-graph-syncer", tag = "v0.2.1" }
daml-codegen-runtime = { git = "https://github.com/gyorgybalazsi/daml-rust-codegen" }
serde = { version = "1", features = ["derive"] }
```

and include the file, for example with `include!("model.rs");` or by
copying it into `src/`.

## Templates, choices and interfaces

Like the official Java and TypeScript codegens, the generated code is an API
for the ledger, not only data types:

- **Templates** implement `daml_codegen_runtime::Template`: `TYPE_ID`
  (package ID, package name, version, module, entity), `create_command()`,
  `create_and_exercise(...)`, `cumulative_filter(...)` and
  `from_created_event(...)`, which decodes a `Contract { id, data }` and
  matches upgraded versions of the package by package name.
- **Choices** are constants on the template or interface type, named after
  the Daml choice and typed by argument and result:
  `Iou::CHOICE_Transfer: Choice<Iou, Transfer, ContractId<Iou>>`.
- **Contract IDs** are typed: Daml's `ContractId Iou` becomes
  `ContractId<Iou>`, and `cid.exercise(&Iou::CHOICE_Transfer, &arg)` builds the
  `ExerciseCommand`.
- **Interfaces** become uninhabited types (`pub enum Holding {}`) that
  implement `daml_codegen_runtime::Interface`, with the interface ID, the view
  type, choice constants, `cumulative_filter(include_view, include_blob)` and
  `from_created_event(...)`, which decodes the view from the event's
  `interface_views`. Templates implement `Implements<Holding>` for each
  interface they implement, so `cid.to_interface::<Holding>()` is checked at
  compile time; `unsafe_from_interface()` converts back.

```rust
use daml_codegen_runtime::{ContractId, Interface, Template};

let create = holding.create_command();
let holding_cid: ContractId<Holding> = cid.to_interface::<Holding>();
let cmd = holding_cid.exercise(&Holding::CHOICE_Archive, &Archive {});
// try_from_created_event returns a DecodeError saying why instead of None.
if let Some(c) = Holding::from_created_event(&event) {
    println!("{} holds {}", c.view.owner, c.view.amount);
}
```

Interface methods are not exposed; like the official codegens, the
generated code only covers what the Ledger API can see.

## Example output

`generated/` holds the output for the example Daml projects in `_daml/`
(`daml-ticketoffer`, `daml-nested-test` and `daml-e2e`) and for two Splice token-standard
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

The `e2e` crate runs the code generated from `_daml/daml-e2e` against a live
ledger: it creates contracts, exercises template and interface choices, and
decodes created events, interface views and choice results.
`_daml/daml-e2e/test/daml/Test.daml` is the same scenario as a Daml script.
One command runs both; it needs `dpm`, `just` and Nushell (`nu`):

```
just e2e           # builds the DARs, runs the Daml script, starts dpm sandbox,
                   # runs the Rust test against it, and stops the sandbox
```

`just sandbox` and `just sandbox-stop` start and stop the sandbox alone (Ledger
API on localhost:6865), for running `DAML_LEDGER_URL=http://localhost:6865
cargo test -p e2e` by hand. Without `DAML_LEDGER_URL` the Rust test does
nothing. It fails if `generated/e2e_structs.rs` names other package IDs than
the DAR; `cargo test` at the root regenerates it. CI runs `just e2e` on every
push.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
