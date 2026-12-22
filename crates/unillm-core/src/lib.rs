//! Shared foundations for UniLLM.

use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    InvalidDimension {
        name: &'static str,
        value: usize,
        reason: &'static str,
    },
    ParameterCountOverflow,
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDimension {
                name,
                value,
                reason,
            } => {
                write!(f, "invalid {name} dimension {value}: {reason}")
            }
            Self::ParameterCountOverflow => write!(f, "parameter count overflow"),
        }
    }
}

impl Error for CoreError {}
