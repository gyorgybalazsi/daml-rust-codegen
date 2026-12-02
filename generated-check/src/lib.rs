//! Compiles the checked-in generated code. Each file is included in its own
//! module, with the same dependencies a user of the generated code adds.
#![allow(clippy::all)]

pub mod ticketoffer {
    include!("../../generated/ticketoffer_structs.rs");
}

pub mod nested_test {
    include!("../../generated/nested_test_structs.rs");
}

pub mod splice_holding_v1 {
    include!("../../generated/splice_holding_v1.rs");
}

pub mod splice_dummy_holding {
    include!("../../generated/splice_dummy_holding.rs");
}

/// Daml types named `Option`, `Box`, `Some`, `None` and `Vec`, built by a
/// codegen unit test (no DAR has them).
pub mod shadowing {
    include!("../../generated/shadowing_structs.rs");
}
