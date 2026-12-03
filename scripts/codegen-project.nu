# Builds a Daml project (a daml.yaml or multi-package.yaml folder) with dpm
# and generates Rust code for all its DARs in one run, so packages they share
# are generated once.

def main [project: path, output: path] {
    let root = ($env.FILE_PWD | path dirname)
    let project = ($project | path expand)
    let output = ($output | path expand)
    cd $project
    # --all builds every package of a multi-package.yaml; a single daml.yaml
    # project builds with a plain dpm build.
    if ("multi-package.yaml" | path exists) {
        ^dpm build --all
    } else {
        ^dpm build
    }
    let dars = (glob $"($project)/**/.daml/dist/*.dar" | sort)
    if ($dars | is-empty) {
        error make {msg: $"dpm built no DARs under ($project)"}
    }
    print $"generating ($output) from:"
    $dars | each {|d| print $"  ($d)" } | ignore
    cd $root
    let args = ($dars | each {|d| ["--dar" $d] } | flatten)
    ^cargo run --release -- ...$args -o $output
}
