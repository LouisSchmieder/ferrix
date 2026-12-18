//! IDs and types shared by the Ferrix crates. Also compiles to WASM.

pub fn   breaks_format() {}

pub fn breaks_clippy(value: Option<u8>) -> u8 {
    value.unwrap()
}

#[test]
fn breaks_tests() {
    assert_eq!(1, 2);
}

#[cfg(target_arch = "wasm32")]
compile_error!("breaks the WASM build");
