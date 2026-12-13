#![forbid(unsafe_code)]

use std::num::{NonZeroU64, NonZeroUsize};

use p256::{ecdsa::SigningKey, pkcs8::EncodePublicKey};
use serde_json::json;
use vimbai_service_security::{
    compliance::{
        assessment::AssessmentTrust, frameworks::Framework, mappings::Mapping,
        requirements::Requirement, AssessmentPolicy, Control, Status, EXCEPTION_KIND,
        OBSERVATION_KIND,
    },
    key_policy::security_domains::KeyDomain,
};

#[path = "support/signed_envelope.rs"]
mod signed_envelope;

#[test]
fn evidence_pass_failure_staleness_and_exception_are_distinct() {
    let observer = SigningKey::from_slice(&[35; 32]).unwrap();
    let approver = SigningKey::from_slice(&[36; 32]).unwrap();
    let observer_public = observer.verifying_key().to_public_key_der().unwrap();
    let approver_public = approver.verifying_key().to_public_key_der().unwrap();
    let control = Control::LedgerIntegrity;
    let mapping =
        Mapping::reviewed(Framework::Soc2Tsc2017Pof2022, "PI1.1".into(), control).unwrap();
    let requirement = Requirement {
        control,
        maximum_evidence_age: NonZeroU64::new(100).unwrap(),
        maximum_exception_duration: NonZeroU64::new(30),
    };
    let policy = AssessmentPolicy::new(
        KeyDomain::new("book".into(), Some("org".into())).unwrap(),
        &"1".repeat(64),
        &[requirement],
        &[mapping],
        AssessmentTrust {
            observer_spki: observer_public.as_bytes(),
            exception_approver_spki: approver_public.as_bytes(),
            maximum_envelope_bytes: NonZeroUsize::new(4000).unwrap(),
        },
    )
    .unwrap();

    let scope = json!({
        "book_id": "book", "organisation_id": "org",
        "assessment": policy.digest(), "control": control, "artifact_sha256": "2".repeat(64),
    });
    let make_observation = |outcome| {
        signed_envelope::envelope(
            &observer,
            json!({
                "kind": OBSERVATION_KIND, "scope": &scope, "observed_at": 50, "outcome": outcome,
            }),
        )
    };
    let observation = make_observation("failed");
    let passing = make_observation("passed");
    let exception_doc = json!({
        "kind": EXCEPTION_KIND, "scope": &scope, "issued_at": 52, "until": 65,
        "justification_sha256": "3".repeat(64), "compensating_evidence_sha256": "4".repeat(64),
    });
    let exception = signed_envelope::envelope(&approver, exception_doc.clone());
    let unauthorized = signed_envelope::envelope(&observer, exception_doc);
    let status = |events: &[&str], exceptions: &[&str], now| {
        policy.assess(events, exceptions, now).unwrap().controls[0].status
    };
    assert_eq!(status(&[], &[], 50), Status::Missing);
    assert_eq!(status(&[&passing], &[], 50), Status::Supported);
    assert_eq!(status(&[&observation], &[], 50), Status::Failed);
    assert_eq!(
        status(&[&observation], &[&exception], 52),
        Status::ExceptionActive
    );
    assert_eq!(status(&[&observation], &[&exception], 65), Status::Failed);
    assert_eq!(status(&[&observation], &[&exception], 150), Status::Stale);
    assert!(policy
        .assess(&[&observation], &[&unauthorized], 52)
        .is_err());
    assert!(policy.assess(&[&passing], &[&exception], 52).is_err());
    assert!(policy.assess(&[&passing], &[], 49).is_err());
    let mut foreign_scope = scope;
    foreign_scope["book_id"] = json!("foreign");
    let foreign = signed_envelope::envelope(
        &observer,
        json!({
            "kind": OBSERVATION_KIND, "scope": foreign_scope, "observed_at": 50, "outcome": "passed",
        }),
    );
    assert!(policy.assess(&[&foreign], &[], 50).is_err());
}

#[test]
fn reviewed_mapping_checks_reference_edition_and_surface() {
    use Control::*;
    use Framework::*;
    for (framework, reference, control) in [
        (Iso27001_2022, "A.8.15", AuditEvidence),
        (Iso27701_2025, "4.1", DataMinimisation),
        (Iso22301_2019, "8.4", IncidentRecovery),
        (Soc2Tsc2017Pof2022, "CC6.1", TenantIsolation),
        (OwaspAsvs500, "v5.0.0-6.2.1", AuthenticationAssurance),
        (OwaspMasvs210, "MASVS-STORAGE-1", MobileDataProtection),
        (NistSsdf11, "PS.2.1", ReleaseIntegrity),
        (
            Jurisdictional,
            "ZW:reviewed-instrument:revision-1:section-1",
            DataMinimisation,
        ),
    ] {
        assert!(Mapping::reviewed(framework, reference.into(), control).is_ok());
    }
    assert!(
        Mapping::reviewed(OwaspAsvs500, "v4.0.3-6.2.1".into(), AuthenticationAssurance).is_err()
    );
    assert!(Mapping::reviewed(Iso22301_2019, "8.4".into(), DataMinimisation).is_err());
    assert!(Mapping::reviewed(
        Jurisdictional,
        "reviewed-instrument:section-1".into(),
        DataMinimisation
    )
    .is_err());
}
