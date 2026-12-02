#!/usr/bin/env nu
# daml-rust-codegen's dev tasks that take more than one line. The justfile runs
# them, and `nu scripts/tasks.nu --help` lists them. Every task moves to the
# repository root first, so it works from anywhere.
#
#   nu scripts/tasks.nu sandbox | sandbox-stop
#   nu scripts/tasks.nu e2e

# The repository: this file's folder's parent, fixed when the script is parsed.
const root = path self ..

# `dpm sandbox` serves the Ledger API on 6865 by default. Its output and its
# pid live in `.sandbox/` (gitignored), so `sandbox-stop` finds it again.
const sandbox_dir = path self ../.sandbox
const sandbox_url = "http://localhost:6865"
const sandbox_ready = "Canton sandbox is ready"

# The Daml project the end-to-end test runs.
const e2e_project = path self ../_daml/daml-e2e

def die [message: string] {
    print -e $"error: ($message)"
    exit 1
}

def main [] {
    help main
}

# --- The sandbox ---

def sandbox-log [] { $sandbox_dir | path join sandbox.log }
def sandbox-pid-file [] { $sandbox_dir | path join sandbox.pid }

def alive [pid: int] {
    (^ps -p $pid | complete).exit_code == 0
}

# The process and all its descendants, children first. `dpm sandbox` starts
# Canton's JVM as a child, which a kill of dpm alone would leave running.
# pgrep -P works on Linux and macOS alike, where setsid does not exist.
def process-tree [pid: int] {
    let children = (^pgrep -P $pid | complete | get stdout | lines | where $it != "" | each {|p| $p | into int })
    $children | each {|c| process-tree $c } | flatten | append $pid
}

# Starts `dpm sandbox` in the background and waits until it says it is ready.
# A sandbox an earlier run left behind is stopped first.
#
# **CI is unset for the sandbox.** Canton refuses to start when CI is set unless
# a protocol version is pinned; without it, the sandbox picks its own.
#
# **A sandbox that dies at start fails at once**, with the end of its log,
# rather than after the whole wait.
@category sandbox
def "main sandbox" [
    --timeout: duration = 4min # how long to wait for the sandbox to be ready
] {
    main sandbox-stop
    if (which dpm | is-empty) {
        die "dpm is not on PATH; the sandbox needs the Daml SDK (https://docs.digitalasset.com)"
    }
    mkdir $sandbox_dir
    let log = (sandbox-log)
    let pid_file = (sandbox-pid-file)
    # The one job Nushell can't do: start a process that outlives it. `sh` only
    # backgrounds it and writes its pid.
    cd ($e2e_project | path join main)
    (^sh -c 'log=$0; pid_file=$1; shift 2; "$@" < /dev/null > "$log" 2>&1 & echo $! > "$pid_file"'
        $log $pid_file env -u CI dpm sandbox)
    let pid = (open --raw $pid_file | str trim | into int)
    print $"Waiting for dpm sandbox \(pid ($pid)\); its output goes to ($log)"
    let deadline = (date now) + $timeout
    loop {
        if (open --raw $log | decode utf-8 | str contains $sandbox_ready) {
            break
        }
        if not (alive $pid) {
            print -e (open --raw $log | decode utf-8 | lines | last 30 | str join "\n")
            rm -f $pid_file
            die $"dpm sandbox exited before it was ready; see ($log)"
        }
        if (date now) > $deadline {
            main sandbox-stop
            die $"dpm sandbox was not ready after ($timeout); see ($log)"
        }
        sleep 1sec
    }
    print $"ready: ($sandbox_url); `just sandbox-stop` stops it"
}

# Stops the sandbox `sandbox` started, and the Canton process under it. No
# sandbox to stop is not an error here. Its log stays, for a look afterwards.
@category sandbox
def "main sandbox-stop" [] {
    let pid_file = (sandbox-pid-file)
    if not ($pid_file | path exists) { return }
    let pid = (open --raw $pid_file | str trim | into int)
    let pids = (process-tree $pid)
    for p in $pids { ^kill -TERM $p | complete | ignore }
    for _ in 1..40 {
        if ($pids | all {|p| not (alive $p) }) { break }
        sleep 500ms
    }
    for p in $pids { ^kill -KILL $p | complete | ignore }
    rm -f $pid_file
}

# --- The end-to-end test ---

# Builds the end-to-end DARs and runs both versions of the scenario: the Daml
# script on Daml Script's in-memory ledger, and the Rust test (`e2e` crate) on a
# `dpm sandbox` this task starts and stops, whether the test passes or fails.
# With DAML_LEDGER_URL set, the Rust test uses that ledger and no sandbox starts.
#
# The Rust test reads the checked-in generated/e2e_structs.rs and fails if the
# DAR's package IDs differ from it; `cargo test` at the root regenerates it.
@category test
def "main e2e" [] {
    cd $e2e_project
    ^dpm build --all
    cd ($e2e_project | path join test)
    ^dpm test
    cd $root
    if ($env.DAML_LEDGER_URL? | is-not-empty) {
        ^cargo test -p e2e --locked -- --nocapture
        return
    }
    main sandbox
    let passed = try {
        with-env {DAML_LEDGER_URL: $sandbox_url} {
            ^cargo test -p e2e --locked -- --nocapture
        }
        true
    } catch {
        false
    }
    main sandbox-stop
    if not $passed {
        print -e "The sandbox's last lines:"
        print -e (open --raw (sandbox-log) | decode utf-8 | lines | last 30 | str join "\n")
        die "the end-to-end test failed"
    }
}
