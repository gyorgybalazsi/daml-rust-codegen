# Splice token-standard DARs

Prebuilt DARs from [hyperledger-labs/splice](https://github.com/hyperledger-labs/splice)
(`daml/dars/`, commit 28167fd), used as test inputs because they need no Daml
SDK to build. They are licensed under the Apache License 2.0, like Splice.

- `splice-api-token-holding-v1-1.0.0.dar`: the `Holding` interface and its view.
- `splice-token-test-dummy-holding-0.0.6.dar`: templates that implement
  `Holding` and `AllocationRequest`, built with `--target=2.3` (package import
  tables) and SDK 3.5.2.
