//! Public Rust domain facade consumed by the browser and CLI.

#![forbid(unsafe_code)]

pub use quadro_domain::port::{
    initial_state, reduce_design_state_json, reduce_design_state_json_ref,
    reduce_design_state_json_with_change,
};
