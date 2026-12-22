//! groundwork's contracts: the ports the services call, and the shape of `groundwork.yaml`.
//! Adapters implement the ports; tests replace only the prompts (an answers file stands in).

pub mod ports;
pub mod state;

pub use ports::*;
pub use state::ProjectState;
