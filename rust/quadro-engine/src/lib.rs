//! Pure-Rust QUADRO domain consumed by the browser frontend.
//!
//! The reducer implementation intentionally points at the exact source file
//! gated by `rust-anything` instead of maintaining a second copy.

#![forbid(unsafe_code)]

#[path = "../../quadro-core/src/js.rs"]
pub mod js;

#[path = "../../quadro-domain/src/port/pinned.rs"]
mod pinned;

#[path = "../../quadro-domain/src/port.rs"]
mod domain;

pub use domain::{
    initial_state, reduce_design_state_json, reduce_design_state_json_ref,
    reduce_design_state_json_with_change,
};
