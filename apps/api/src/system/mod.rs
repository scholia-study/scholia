//! Cross-cutting infrastructure shared across business modules:
//! authentication plumbing, configuration, persistence/session state,
//! email, error types, rate limiting, request validation, and the
//! migration runner. Business logic lives under `crate::modules`; this
//! tree is the substrate it sits on.

pub mod auth;
pub mod cache;
pub mod config;
pub mod email;
pub mod error;
pub mod image;
pub mod media;
pub mod migrate;
pub mod ntfy;
pub mod rate_limit;
pub mod return_path;
pub mod sanitize;
pub mod serde_util;
pub mod state;
pub mod turnstile;
pub mod validation;
