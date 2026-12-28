//! The seam for on-device inference. No model backend ships yet.

use crate::model::SupportLevel;
use crate::relevance::{self, Problem};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Capability {
    Unavailable { reason: String },
    Ready { model: String },
}

pub trait InferenceBackend {
    fn capability(&self) -> Capability;
    /// Returns one step per string.
    fn breakdown(&mut self, task: &str, support: SupportLevel) -> Result<Vec<String>, String>;
}

pub struct NoModel;

impl InferenceBackend for NoModel {
    fn capability(&self) -> Capability {
        Capability::Unavailable {
            reason: "No local model is bundled in this build.".into(),
        }
    }
    fn breakdown(&mut self, _: &str, _: SupportLevel) -> Result<Vec<String>, String> {
        Err("no model".into())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ModelError {
    Backend(String),
    Rejected(Problem),
}

/// Model output is only returned if it passes the relevance check.
pub fn checked_breakdown(
    backend: &mut dyn InferenceBackend,
    task: &str,
    support: SupportLevel,
) -> Result<Vec<String>, ModelError> {
    let steps = backend
        .breakdown(task, support)
        .map_err(ModelError::Backend)?;
    let refs: Vec<&str> = steps.iter().map(String::as_str).collect();
    relevance::check(task, &refs).map_err(ModelError::Rejected)?;
    Ok(steps)
}
