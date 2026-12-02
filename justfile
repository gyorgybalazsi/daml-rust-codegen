# List available recipes
default:
    @just --list

# Generate Rust types from DAR file(s)
# Usage: just codegen output.rs path/to/file.dar [path/to/other.dar ...]
codegen output +dars:
    cargo run --release -- --dar {{dars}} -o {{output}}

# Build the example DARs the tests read (needs dpm on PATH)
build-dars:
    cd _daml/daml-ticketoffer && dpm build --all
    cd _daml/daml-nested-test && dpm build --all
    cd _daml/daml-e2e && dpm build --all

# Build the example DARs, run the tests (they regenerate generated/*.rs),
# then check that the generated code compiles
test: build-dars
    cargo test
    cargo test -p generated-check

tasks := "nu --no-config-file " + quote(justfile_directory() / "scripts/tasks.nu")

# Start dpm sandbox in the background (Ledger API on localhost:6865) and wait until it is ready
sandbox:
    @{{tasks}} sandbox

# Stop the sandbox started by `sandbox`
sandbox-stop:
    @{{tasks}} sandbox-stop

# Build the e2e DARs, run the Daml script, and run the Rust end-to-end test against a sandbox it starts and stops
e2e:
    @{{tasks}} e2e
