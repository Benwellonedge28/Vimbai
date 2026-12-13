use p256::ecdsa::SigningKey;
use vimbai_service_security::{
    key_policy::security_domains::KeyDomain,
    offline_security::time::{
        clock_rollback::ClockAnchor, trusted_time_contract::TrustedTimeWindow,
    },
};

pub struct DelegationFixture {
    pub domain: KeyDomain,
    pub time: TrustedTimeWindow,
    pub root: SigningKey,
    pub branch: SigningKey,
    pub leaf: SigningKey,
}

impl DelegationFixture {
    pub fn new() -> Self {
        Self {
            domain: KeyDomain::new("book-a".into(), Some("organisation-a".into())).unwrap(),
            time: TrustedTimeWindow::from_provider(
                110,
                112,
                2,
                ClockAnchor::from_retained_bound(109),
            )
            .unwrap(),
            root: SigningKey::from_slice(&[71; 32]).unwrap(),
            branch: SigningKey::from_slice(&[72; 32]).unwrap(),
            leaf: SigningKey::from_slice(&[73; 32]).unwrap(),
        }
    }
}
