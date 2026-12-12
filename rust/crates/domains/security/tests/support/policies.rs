use std::num::NonZeroU64;

use p256::pkcs8::EncodePublicKey;
use vimbai_common::hash::sha256_hex;
use vimbai_service_security::delegation::{
    constraints::DelegationConstraints, expiration::DelegationWindow, model::DelegationRoot,
    scope::DelegationScope,
};

use super::fixtures::DelegationFixture;

pub fn root_authority(fixture: &DelegationFixture) -> (DelegationRoot, String, String) {
    let revision = sha256_hex(b"fixture revision");
    let epoch = sha256_hex(b"fixture revocation epoch");
    let der = fixture.root.verifying_key().to_public_key_der().unwrap();
    let scope = DelegationScope::new(
        fixture.domain.clone(),
        None,
        vec!["journal:post".into(), "journal:reverse".into()],
    )
    .unwrap();
    let bounds = DelegationConstraints {
        window: DelegationWindow::new(90, 180).unwrap(),
        maximum_operations: NonZeroU64::new(12).unwrap(),
        remaining_hops: 2,
    };
    let root = DelegationRoot::from_authority(
        "owner".into(),
        der.as_bytes(),
        revision.clone(),
        scope,
        bounds,
    )
    .unwrap();
    (root, revision, epoch)
}
