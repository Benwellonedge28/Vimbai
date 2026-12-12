//! Refuse backup key material from files with exposed permissions.

use std::fs::File;

use vimbai_store::{read::refused, StoreError};

pub fn require_private_key_file(file: &File) -> Result<(), StoreError> {
    let denied = || refused("security.recovery.private_key_file_required");
    let metadata = file.metadata().map_err(|_| denied())?;
    if !metadata.is_file() || !private_mode(&metadata) {
        return Err(denied());
    }
    Ok(())
}

#[cfg(unix)]
fn private_mode(metadata: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o077 == 0
}

#[cfg(not(unix))]
fn private_mode(_metadata: &std::fs::Metadata) -> bool {
    // This file provider cannot inspect the platform's key-file ACLs.
    false
}

pub fn require_controlled_configuration(file: &File) -> Result<(), StoreError> {
    let denied = || refused("security.recovery.controlled_configuration_required");
    let metadata = file.metadata().map_err(|_| denied())?;
    if !metadata.is_file() || !controlled_mode(&metadata) {
        return Err(denied());
    }
    Ok(())
}

#[cfg(unix)]
fn controlled_mode(metadata: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o022 == 0
}

#[cfg(not(unix))]
fn controlled_mode(_metadata: &std::fs::Metadata) -> bool {
    false
}
