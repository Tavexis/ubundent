//! UBUNDENT Core
//!
//! Shared domain types, event definitions, process identity, investigation identifiers,
//! error abstractions, configuration types, and shared validation.

pub mod config;
pub mod error;
pub mod event;
pub mod identity;
pub mod investigation;
pub mod provenance;
pub mod relationship;
pub mod time;
pub mod validation;

pub use config::*;
pub use error::*;
pub use event::*;
pub use identity::*;
pub use investigation::*;
pub use provenance::*;
pub use relationship::*;
pub use time::*;
pub use validation::*;
