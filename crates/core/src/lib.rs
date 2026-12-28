//! Platform-independent logic for Unstuck.
//!
//! No clocks, files (except `store`), network or UI: callers pass time in, so the
//! same code can run natively and in WebAssembly.

pub mod ai;
pub mod braindump;
pub mod date;
mod everyday;
pub mod focus;
pub mod intent;
pub mod json;
pub mod model;
pub mod planner;
mod playbooks;
pub mod relevance;
pub mod room;
pub mod store;
pub mod stuck;
pub mod vision;
