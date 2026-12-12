//! Creusot verification entry point for toy-heaan-ckks.
//!
//! Each module below is a source file of the main crate, included as-is.
//! An included file may only depend on `std` and `creusot_std`.
//!
//! The inline `math` module mirrors `src/math/`, so child modules such as
//! `modular/proofs.rs` resolve exactly as in the main crate.

#[path = "../../../src/math"]
pub mod math {
    pub mod modular;
}
