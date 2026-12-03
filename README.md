# daml-rust-codegen

Generates Rust types from Daml DAR packages: one struct per template and choice
record, plus the nested records, variants, enums, type aliases, and generic
types they use, laid out in modules that mirror the Daml packages and modules.

The generated code targets the Canton Ledger API v2. It depends on one crate,
this repository's `daml-codegen-runtime` (typed contract IDs, template and
interface IDs, choices), which re-exports the two crates it builds on from
[canton-event-graph-syncer](https://github.com/gyorgybalazsi/canton-event-graph-syncer):
`ledger-api` (gRPC bindings) and `daml-type-rep` (Daml built-in types and the
`LapiAccess` / `ToCreateArguments` traits). Every generated type implements `LapiAccess` (conversion to and from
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

There are two ways to run the codegen. Either way, **generate all the DARs a
crate uses in one run.** Two runs that share a dependency (the Daml standard
library, a Splice API package) each get their own copy of its types, and the
copies are different Rust types: a `Holding` from one doesn't fit where the
other expects one.

### From a build script

Generated code then stays in step with the DAR, and nothing generated is
checked in.

```toml
[build-dependencies]
daml-rust-codegen = { git = "https://github.com/gyorgybalazsi/daml-rust-codegen", tag = "v0.2.0", default-features = false }
```

```rust
// build.rs
fn main() {
    daml_rust_codegen::Codegen::new()
        .dar("daml/.daml/dist/my-model-1.0.0.dar")
        .dar("daml/dars/splice-api-token-holding-v1-1.0.0.dar")
        .build_script("daml_model.rs") // also reruns when a DAR changes
        .expect("generating Rust code from the DARs");
}
```

```rust
// src/lib.rs
pub mod model {
    include!(concat!(env!("OUT_DIR"), "/daml_model.rs"));
}
```

The build then needs `protoc`, like any build of this crate.

### From the command line

```
cargo install --git https://github.com/gyorgybalazsi/daml-rust-codegen --tag v0.2.0 daml-rust-codegen
daml-rust-codegen --dar model.dar --dar splice-api-token-holding-v1-1.0.0.dar -o src/model.rs
```

From a clone, `cargo run --release -- --dar ... -o model.rs` does the same, and
`just codegen model.rs a.dar b.dar` wraps it. `just codegen-project
path/to/daml-project model.rs` builds a Daml project (a `daml.yaml` or
`multi-package.yaml` folder) with `dpm` and generates code for every DAR it
built, in one run.

Checking the output in suits a library crate that others use without the
DAR; for an application, the build script keeps code and DAR from drifting.

To use the output, add the runtime crate to your project. The generated code
names no other crate: the runtime re-exports `ledger-api`, `daml-type-rep` and
`serde`, so their versions always match what the code was generated for.

```toml
[dependencies]
daml-codegen-runtime = { git = "https://github.com/gyorgybalazsi/daml-rust-codegen", tag = "v0.2.0" }
```

`v0.2.0` is the first release with the runtime crate and the build-script API;
until it is tagged, use `branch = "main"` here and above. To use those crates in your own code, import them through the runtime:
`use daml_codegen_runtime::{daml_type_rep, ledger_api};`.


## Templates, choices and interfaces

Like the official Java and TypeScript codegens, the generated code is an API
for the ledger, not only data types:

- **Templates** implement `daml_codegen_runtime::Template`: `TYPE_ID`
  (package ID, package name, version, module, entity), `create()`,
  `create_and_exercise(...)`, `cumulative_filter(...)`,
  `from_created_event(...)`, which decodes a `Contract { id, data }` and
  matches upgraded versions of the package by package name, and
  `created_in(&tx)` / `archived_in(&tx)` for a transaction's contracts.
- **Choices** are constants on the template or interface type, named after
  the Daml choice and typed by argument and result:
  `Iou::CHOICE_Transfer: Choice<Iou, Transfer, ContractId<Iou>>`.
- **Contract IDs** are typed: Daml's `ContractId Iou` becomes
  `ContractId<Iou>`, and `cid.exercise(&Iou::CHOICE_Transfer, &arg)` builds an
  `Update<ContractId<Iou>>` (see below).
- **Interfaces** become uninhabited types (`pub enum Holding {}`) that
  implement `daml_codegen_runtime::Interface`, with the interface ID, the view
  type, choice constants, `cumulative_filter(include_view, include_blob)` and
  `from_created_event(...)`, which decodes the view from the event's
  `interface_views`. Templates implement `Implements<Holding>` for each
  interface they implement, so `cid.to_interface::<Holding>()` is checked at
  compile time; `unsafe_from_interface()` converts back.

```rust
use daml_codegen_runtime::{ContractId, Interface, Template};

let holding_cid: ContractId<Holding> = cid.to_interface::<Holding>();
let archive = holding_cid.exercise(&Holding::CHOICE_Archive, &Archive {});
// try_from_created_event returns a DecodeError saying why instead of None.
if let Some(c) = Holding::from_created_event(&event) {
    println!("{} holds {}", c.view.owner, c.view.amount);
}
```

## Submitting commands

`create()`, `create_and_exercise(...)` and `exercise(...)` return an
`Update<R>`: the `Command`, plus what it leaves in the transaction, so its
result decodes as `R` (the new `ContractId<T>` for a create, the choice's
result type for an exercise). A `Submission` collects updates into the Ledger
API's `Commands` (with a fresh command ID, parties, disclosed contracts,
synchronizer, package preference and deduplication) and returns a `Pending<R>`
for each, which finds its result by the update's position among the
transaction's root events.

```rust
use daml_codegen_runtime::{Submission, Template, disclosed_contract};

let mut submission = Submission::new("my-app")
    .act_as(&alice)
    .disclose(disclosed_contract(&factory_event)?); // needs the created-event blob
let new_iou = submission.add(iou.create());
let transfer = submission.add(old_cid.exercise(&Iou::CHOICE_Transfer, &arg));

// With the `client` feature, or send `submission.request()` with your own
// CommandServiceClient.
let tx = client.submit(&submission).await?;
let iou_cid: ContractId<Iou> = new_iou.result(&tx)?;
let transferred: ContractId<Iou> = transfer.result(&tx)?;
```

`submission.request()` asks for the transaction in the ledger-effects shape
with every event of the submitting and reading parties, which is what result
decoding needs: each command's root event is visible to a submitter. Add
`.filter(Holding::cumulative_filter(true, false))` to get interface views
too. The bare commands are still there (`create_command()`,
`exercise_command(...)`, `create_and_exercise_command(...)`), and an
`Update` converts into a `Command`, e.g. for interactive submission.

The `client` feature adds `LedgerClient`, a thin wrapper over the
`ledger-api` crate's tonic clients: `connect(url)` (TLS for `https://`),
`with_token(jwt)` for participants that require authentication, `submit`,
`submit_update`, `active_contracts`, `upload_dar` and `allocate_party`.
`request(msg)` adds the token to a request for any other service.

Interface methods are not exposed; like the official codegens, the
generated code only covers what the Ledger API can see.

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
