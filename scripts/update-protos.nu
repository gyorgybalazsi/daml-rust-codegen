# Fetches the Daml-LF archive protos for the Canton version in daml-sdk-version
# into resources/protobuf, and records that version next to them. build.rs
# compiles what is there and never downloads anything itself.

const CANTON_RAW = "https://raw.githubusercontent.com/digital-asset/canton"
const CANTON_PROTO_DIR = "community/daml-lf/archive/src/main/protobuf/com/digitalasset/daml/lf/archive"
const TARGET_DIR = "resources/protobuf/com/digitalasset/daml/lf/archive"
const PROTO_FILES = ["daml_lf.proto", "daml_lf2.proto"]

def main [] {
    let version = (open --raw daml-sdk-version | str trim)
    for file in $PROTO_FILES {
        let url = $"($CANTON_RAW)/v($version)/($CANTON_PROTO_DIR)/($file)"
        print $"fetching ($url)"
        let body = try {
            http get --raw $url
        } catch {
            error make {msg: $"could not fetch ($file) for Canton ($version); check that the tag v($version) exists at https://github.com/digital-asset/canton/tags"}
        }
        $body | save --force $"($TARGET_DIR)/($file)"
    }
    $"($version)\n" | save --force resources/protobuf/daml-lf-version
    print $"Daml-LF protos are now from Canton ($version)"
}
