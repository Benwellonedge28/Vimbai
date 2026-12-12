//! Classify a recovery error without printing payloads, secrets or local paths.

use std::{error::Error, io};
use vimbai_store::StoreError;

pub fn recovery_code(error: &(dyn Error + 'static)) -> &'static str {
    if let Some(error) = error.downcast_ref::<StoreError>() {
        return match error {
            StoreError::NotFound => "security.recovery.input_unavailable",
            StoreError::Forbidden(_) => "security.recovery.not_authorised",
            StoreError::Conflict(_) => "security.recovery.integrity_conflict",
            StoreError::Invalid(_) | StoreError::BadRequest(_) => "security.recovery.invalid_input",
            StoreError::Graph(_) => "security.recovery.provider_error",
        };
    }
    if let Some(error) = error.downcast_ref::<io::Error>() {
        return match error.kind() {
            io::ErrorKind::PermissionDenied => "security.recovery.not_authorised",
            io::ErrorKind::NotFound => "security.recovery.input_unavailable",
            _ => "security.recovery.io_error",
        };
    }
    "security.recovery.invalid_configuration_or_arguments"
}
