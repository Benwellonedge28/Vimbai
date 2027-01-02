//! Containers from other versions: detecting which version wrote one, agreeing on features, reading older containers
//! and moving them forward without losing what they said.

pub mod feature_negotiation;
pub mod legacy_reader;
pub mod migration;
pub mod version_detection;
