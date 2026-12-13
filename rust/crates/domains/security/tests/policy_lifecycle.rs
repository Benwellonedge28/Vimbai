#![forbid(unsafe_code)]

use std::{collections::BTreeSet, num::NonZeroUsize};

use p256::{ecdsa::SigningKey, pkcs8::EncodePublicKey};
use serde_json::{json, Map, Value};
use vimbai_service_security::{
    access_evidence::integrity::checkpoint_contract::CHECKPOINT_KIND,
    context::{action::Action, resource::Resource},
    evaluation::{evaluate_protected, EvaluationBudget, ProtectedRequest, Verdict},
    key_policy::{
        book_keys::BookKeys, lifecycle::generation_requirements::KeyLifetime,
        security_domains::KeyDomain, signing_keys::PublicationKey,
    },
    policies::{registry::SnapshotBudget, repositories::AuthorityRepository},
};
use vimbai_store::{sqlite::SqliteGraph, Records, StoreError, SECURITY_AUTHORITY_REVISION};

#[path = "support/authority.rs"]
mod authority;
use authority::{budget, context, context_for_org, envelope, snapshot, snapshot_for_scope};

#[test]
fn active_authority_remains_pinned_across_reload_and_rejects_rollback() {
    let path = std::env::temp_dir().join(format!(
        "vimbai-authority-{}.sqlite",
        vimbai_common::ids::service_id()
    ));
    let graph = SqliteGraph::open(&path).unwrap();
    let key = SigningKey::from_slice(&[21; 32]).unwrap();
    let public = key.verifying_key().to_public_key_der().unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let actor = context("actor", "book", now);
    let repository =
        AuthorityRepository::for_configured_book(&graph, "book", public.as_bytes(), budget());
    let signed = snapshot(&key, now, None, false, false);
    let first = repository.activate(&actor, None, &signed).unwrap();
    assert_eq!(repository.activate(&actor, None, &signed).unwrap(), first);

    let revised = snapshot(&key, now, Some(&first), true, false);
    let second = repository.activate(&actor, Some(&first), &revised).unwrap();
    assert!(repository.load_pinned(&actor, &first).is_err());
    assert!(repository.activate(&actor, Some(&second), &signed).is_err());
    let archive = Records::new(&graph, SECURITY_AUTHORITY_REVISION)
        .get(actor.scope(), &first)
        .unwrap();
    assert_eq!(archive["successor"], second.as_str());
    drop(graph);

    let graph = SqliteGraph::open(&path).unwrap();
    let repository =
        AuthorityRepository::for_configured_book(&graph, "book", public.as_bytes(), budget());
    let stored = repository.load_pinned(&actor, &second).unwrap();
    let resource = Resource::new("book".into(), "journal-1".into()).unwrap();
    let action = Action::new("post".into()).unwrap();
    let attributes = Map::new();
    let decimal_fields = BTreeSet::new();
    let request = ProtectedRequest::from_executor(
        "journal",
        &resource,
        &action,
        b"journal",
        &attributes,
        &decimal_fields,
    )
    .unwrap();
    let decision = evaluate_protected(
        &actor,
        &request,
        &stored.for_context(&actor).unwrap(),
        EvaluationBudget {
            rules: budget().records,
            decimal_digits: budget().records,
        },
        (now as i64) * 1_000_000,
    )
    .unwrap();
    assert_eq!(decision.verdict(), Verdict::Deny);
    assert!(repository
        .load_pinned(&context("actor", "other-book", now), &second)
        .is_err());
    drop(graph);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn unverified_publication_preserves_the_empty_authority() {
    let graph = SqliteGraph::in_memory().unwrap();
    let key = SigningKey::from_slice(&[23; 32]).unwrap();
    let other_key = SigningKey::from_slice(&[24; 32]).unwrap();
    let public = key.verifying_key().to_public_key_der().unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let actor = context("actor", "book", now);
    let repository =
        AuthorityRepository::for_configured_book(&graph, "book", public.as_bytes(), budget());
    let expired = snapshot(&key, now.saturating_sub(301), None, false, false);
    assert!(repository.activate(&actor, None, &expired).is_err());
    let wrong = snapshot(&other_key, now, None, false, false);
    assert!(repository.activate(&actor, None, &wrong).is_err());
    let signed = snapshot(&key, now, None, false, false);
    assert!(repository
        .activate(&context("other-actor", "book", now), None, &signed)
        .is_err());
    assert!(repository.activate(&actor, None, &signed).is_ok());
}

#[test]
fn a_standalone_book_uses_its_own_policy_namespace() {
    let graph = SqliteGraph::in_memory().unwrap();
    let key = SigningKey::from_slice(&[25; 32]).unwrap();
    let public = key.verifying_key().to_public_key_der().unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let local = context_for_org("actor", "book", None, now);
    let repository =
        AuthorityRepository::for_configured_book(&graph, "book", public.as_bytes(), budget());
    let document = snapshot_for_scope(&key, now, None, false, false, None);
    let revision = repository.activate(&local, None, &document).unwrap();
    let stored = repository.load_pinned(&local, &revision).unwrap();
    assert!(stored.for_context(&local).unwrap().organisation.is_none());
    assert!(repository
        .load_pinned(&context("actor", "book", now), &revision)
        .is_err());
}

fn configured_key(
    key: &SigningKey,
    lifetime: KeyLifetime,
    revoked_at: Option<u64>,
) -> PublicationKey {
    let public = key.verifying_key().to_public_key_der().unwrap();
    PublicationKey::from_spki(public.as_bytes(), lifetime, revoked_at).unwrap()
}

#[test]
fn a_rotated_key_can_advance_the_pinned_revision_and_a_revoked_key_fails_closed() {
    let graph = SqliteGraph::in_memory().unwrap();
    let old = SigningKey::from_slice(&[31; 32]).unwrap();
    let new = SigningKey::from_slice(&[32; 32]).unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let actor = context("actor", "book", now);
    let domain = || KeyDomain::new("book".into(), Some("org".into())).unwrap();
    let original = KeyLifetime {
        not_before: now - 60,
        publish_until: now + 120,
        verify_until: now + 600,
    };
    let initial_keys =
        BookKeys::from_trusted_configuration(domain(), [configured_key(&old, original, None)])
            .unwrap();
    let initial = AuthorityRepository::for_trusted_keys(&graph, &initial_keys, budget());
    let first = initial
        .activate(&actor, None, &snapshot(&old, now - 10, None, false, false))
        .unwrap();

    let revoked =
        BookKeys::from_trusted_configuration(domain(), [configured_key(&old, original, Some(now))])
            .unwrap();
    assert!(
        AuthorityRepository::for_trusted_keys(&graph, &revoked, budget())
            .load_pinned(&actor, &first)
            .is_err()
    );

    let retired = configured_key(
        &old,
        KeyLifetime {
            publish_until: now - 1,
            ..original
        },
        None,
    );
    let active = configured_key(
        &new,
        KeyLifetime {
            not_before: now - 5,
            ..original
        },
        None,
    );
    let old_id = retired.id().to_owned();
    let new_id = active.id().to_owned();
    let rotated_keys = BookKeys::from_trusted_configuration(domain(), [retired, active]).unwrap();
    rotated_keys.require_rotation(&old_id, &new_id).unwrap();
    let rotated = AuthorityRepository::for_trusted_keys(&graph, &rotated_keys, budget());
    assert!(rotated.load_pinned(&actor, &first).is_ok());
    let stale_signer = snapshot(&old, now - 10, Some(&first), true, false);
    assert!(rotated
        .activate(&actor, Some(&first), &stale_signer)
        .is_err());
    let successor = snapshot(&new, now, Some(&first), true, false);
    let second = rotated.activate(&actor, Some(&first), &successor).unwrap();
    assert!(rotated.load_pinned(&actor, &second).is_ok());
}

#[test]
fn checkpointed_load_rejects_rollback_and_publication_key_reuse() {
    let graph = SqliteGraph::in_memory().unwrap();
    let publisher = SigningKey::from_slice(&[33; 32]).unwrap();
    let checkpoint_signer = SigningKey::from_slice(&[34; 32]).unwrap();
    let publication_key = publisher.verifying_key().to_public_key_der().unwrap();
    let checkpoint_key = checkpoint_signer
        .verifying_key()
        .to_public_key_der()
        .unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let actor = context("actor", "book", now);
    let repository = AuthorityRepository::for_configured_book(
        &graph,
        "book",
        publication_key.as_bytes(),
        budget(),
    );
    let revision = repository
        .activate(&actor, None, &snapshot(&publisher, now, None, false, false))
        .unwrap();
    let mut document = json!({
        "kind": CHECKPOINT_KIND, "book_id": "book", "organisation_id": "org",
        "sequence": 1, "previous_checkpoint": null, "authority_revision": revision,
        "issued_at": now, "expires_at": now + 300,
    });
    let reused_key = envelope(&publisher, document.clone());
    assert!(repository
        .load_checkpointed(&actor, &reused_key, publication_key.as_bytes(), None)
        .is_err());
    let first = envelope(&checkpoint_signer, document.clone());
    let (_, first_anchor) = repository
        .load_checkpointed(&actor, &first, checkpoint_key.as_bytes(), None)
        .unwrap();
    document["sequence"] = json!(2);
    document["previous_checkpoint"] = json!(first_anchor.digest());
    let successor = envelope(&checkpoint_signer, document);
    let (_, second_anchor) = repository
        .load_checkpointed(
            &actor,
            &successor,
            checkpoint_key.as_bytes(),
            Some(&first_anchor),
        )
        .unwrap();
    assert_eq!(second_anchor.sequence(), 2);
    assert!(repository
        .load_checkpointed(
            &actor,
            &first,
            checkpoint_key.as_bytes(),
            Some(&second_anchor),
        )
        .is_err());
}

#[test]
fn signed_successor_preview_reuses_the_evaluator_and_keeps_the_head() {
    use vimbai_service_security::{
        policies::simulation::{
            impact::Impact,
            scenarios::{Scenario, ScenarioBudget},
        },
        verification::decision_verification,
    };

    let graph = SqliteGraph::in_memory().unwrap();
    let key = SigningKey::from_slice(&[29; 32]).unwrap();
    let wrong_key = SigningKey::from_slice(&[30; 32]).unwrap();
    let public = key.verifying_key().to_public_key_der().unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let actor = context("actor", "book", now);
    let outsider = context("other-actor", "book", now);
    let foreign = context_for_org("actor", "book", Some("foreign"), now);
    let repository =
        AuthorityRepository::for_configured_book(&graph, "book", public.as_bytes(), budget());
    let first = repository
        .activate(&actor, None, &snapshot(&key, now, None, false, false))
        .unwrap();
    let proposed = snapshot(&key, now, Some(&first), true, false);
    let resource = Resource::new("book".into(), "journal-1".into()).unwrap();
    let action = Action::new("post".into()).unwrap();
    let attributes = Map::new();
    let decimals = BTreeSet::new();
    let request = ProtectedRequest::from_executor(
        "journal",
        &resource,
        &action,
        b"private-exact-command",
        &attributes,
        &decimals,
    )
    .unwrap();
    let preview_budget = ScenarioBudget {
        max_scenarios: NonZeroUsize::new(2).unwrap(),
        max_command_and_label_bytes: NonZeroUsize::new(200).unwrap(),
    };
    let evaluation = EvaluationBudget {
        rules: budget().records,
        decimal_digits: budget().records,
    };
    let preview = |scenarios: &[Scenario<'_>]| {
        repository.compare_successor(
            &actor,
            &first,
            &proposed,
            scenarios,
            preview_budget,
            evaluation,
        )
    };
    let report = preview(&[
        Scenario {
            label: "z_unchanged",
            context: &outsider,
            request: &request,
        },
        Scenario {
            label: "a_restricted",
            context: &actor,
            request: &request,
        },
    ])
    .unwrap();
    assert_eq!(report.current_revision(), first.as_str());
    assert_eq!(report.scenarios()[0].label, "a_restricted");
    assert_eq!(report.scenarios()[0].before.verdict, Verdict::Permit);
    assert_eq!(report.scenarios()[0].after.verdict, Verdict::Deny);
    assert_eq!(report.scenarios()[0].impact, Impact::PermitRemoved);
    assert_eq!(report.scenarios()[1].impact, Impact::Unchanged);
    assert!(!serde_json::to_string(&report)
        .unwrap()
        .contains("private-exact-command"));
    assert!(Records::new(&graph, SECURITY_AUTHORITY_REVISION)
        .list(actor.scope(), 2)
        .unwrap()
        .is_empty());
    assert!(preview(&[Scenario {
        label: "foreign",
        context: &foreign,
        request: &request
    }])
    .is_err());
    assert!(preview(&[
        Scenario {
            label: "duplicate",
            context: &actor,
            request: &request
        },
        Scenario {
            label: "duplicate",
            context: &actor,
            request: &request
        },
    ])
    .is_err());
    let scenario = [Scenario {
        label: "ok",
        context: &actor,
        request: &request,
    }];
    let zero_head = snapshot(&key, now, None, true, false);
    let unsigned_by_host = snapshot(&wrong_key, now, Some(&first), true, false);
    for invalid in [&zero_head, &unsigned_by_host] {
        assert!(repository
            .compare_successor(
                &actor,
                &first,
                invalid,
                &scenario,
                preview_budget,
                evaluation
            )
            .is_err());
    }
    assert!(repository
        .compare_successor(
            &outsider,
            &first,
            &proposed,
            &scenario,
            preview_budget,
            evaluation
        )
        .is_err());
    let too_small = ScenarioBudget {
        max_command_and_label_bytes: NonZeroUsize::new(8).unwrap(),
        ..preview_budget
    };
    assert!(repository
        .compare_successor(&actor, &first, &proposed, &scenario, too_small, evaluation)
        .is_err());

    let stored = repository.load_pinned(&actor, &first).unwrap();
    let snapshot = stored.for_context(&actor).unwrap();
    let at = (now as i64) * 1_000_000;
    let evaluated = evaluate_protected(&actor, &request, &snapshot, evaluation, at).unwrap();
    let checked =
        decision_verification::verify(&evaluated, &actor, &request, &snapshot, evaluation, at)
            .unwrap();
    assert_eq!(checked.verdict, Verdict::Permit);
    let changed = ProtectedRequest::from_executor(
        "journal",
        &resource,
        &action,
        b"different",
        &attributes,
        &decimals,
    )
    .unwrap();
    assert!(
        decision_verification::verify(&evaluated, &actor, &changed, &snapshot, evaluation, at)
            .is_err()
    );

    let published = repository
        .activate(&actor, Some(&first), &proposed)
        .unwrap();
    assert_eq!(report.successor_revision(), published.as_str());
    assert!(preview(&scenario).is_err());
}

#[test]
fn organisation_restrictions_cannot_widen_access_or_cross_the_owning_scope() {
    use vimbai_service_security::evaluation::DecisionReason;

    let graph = SqliteGraph::in_memory().unwrap();
    let key = SigningKey::from_slice(&[36; 32]).unwrap();
    let public = key.verifying_key().to_public_key_der().unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let actor = context("actor", "book", now);
    let repository =
        AuthorityRepository::for_configured_book(&graph, "book", public.as_bytes(), budget());
    let baseline = |owner| {
        let envelope: Value =
            serde_json::from_str(&snapshot_for_scope(&key, now, None, false, false, owner))
                .unwrap();
        serde_json::from_str::<Value>(envelope["payload"].as_str().unwrap()).unwrap()
    };
    let mut policy = baseline(Some("org"));
    let mut restriction = policy["book_rules"][0].clone();
    let mut narrowed = restriction.clone();
    narrowed["resource_id"] = json!("manual-journal");
    policy["book_rules"] = json!([narrowed]);

    restriction["resource_id"] = json!("manual-journal");
    restriction["deny"] = json!(true);
    let mut nonrestrictive = restriction.clone();
    nonrestrictive["resource_id"] = json!("outside-the-book-rule");
    nonrestrictive["deny"] = json!(false);
    policy["organisation_restrictions"] =
        json!({"organisation_id":"foreign","rules":[restriction, nonrestrictive]});
    assert!(matches!(
        repository.activate(&actor, None, &envelope(&key, policy.clone())),
        Err(StoreError::Forbidden(_))
    ));
    assert!(matches!(
        repository.load_pinned(&actor, &"f".repeat(64)),
        Err(StoreError::NotFound)
    ));

    let independent = context_for_org("actor", "book", None, now);
    let mut independent_policy = baseline(None);
    independent_policy["organisation_restrictions"] = policy["organisation_restrictions"].clone();
    assert!(matches!(
        repository.activate(&independent, None, &envelope(&key, independent_policy)),
        Err(StoreError::Forbidden(_))
    ));

    policy["organisation_restrictions"]["organisation_id"] = json!("org");
    let mut invalid_target = policy.clone();
    invalid_target["organisation_restrictions"]["rules"][0]["resource_id"] = json!("*");
    assert!(repository
        .activate(&actor, None, &envelope(&key, invalid_target))
        .is_err());

    let insufficient_snapshot = AuthorityRepository::for_configured_book(
        &graph,
        "book",
        public.as_bytes(),
        SnapshotBudget {
            records: NonZeroUsize::new(4).unwrap(),
            ..budget()
        },
    );
    assert!(insufficient_snapshot
        .activate(&actor, None, &envelope(&key, policy.clone()))
        .is_err());

    let revision = repository
        .activate(&actor, None, &envelope(&key, policy))
        .unwrap();
    let active = repository.load_pinned(&actor, &revision).unwrap();
    let snapshot = active.for_context(&actor).unwrap();
    let action = Action::new("post".into()).unwrap();
    let attributes = Map::new();
    let decimals = BTreeSet::new();
    let check = |id: &str, rules: usize| {
        let resource = Resource::new("book".into(), id.into()).unwrap();
        let request = ProtectedRequest::from_executor(
            "journal",
            &resource,
            &action,
            b"journal",
            &attributes,
            &decimals,
        )
        .unwrap();
        let limits = EvaluationBudget {
            rules: NonZeroUsize::new(rules).unwrap(),
            decimal_digits: budget().records,
        };
        let decision = evaluate_protected(
            &actor,
            &request,
            &snapshot,
            limits,
            (now as i64) * 1_000_000,
        )
        .unwrap();
        (decision.verdict(), decision.reason())
    };
    assert_eq!(
        check("manual-journal", 40),
        (Verdict::Deny, Some(DecisionReason::BookRestriction))
    );
    assert_eq!(
        check("outside-the-book-rule", 40),
        (Verdict::Deny, Some(DecisionReason::BookPolicyMissing))
    );
    assert_eq!(
        check("manual-journal", 2),
        (
            Verdict::Indeterminate,
            Some(DecisionReason::EvaluationBudgetExhausted)
        )
    );
}

#[test]
fn resource_specific_restrictions_combine_with_general_book_policy_at_the_effective_boundary() {
    use vimbai_service_security::evaluation::DecisionReason;

    let graph = SqliteGraph::in_memory().unwrap();
    let key = SigningKey::from_slice(&[37; 32]).unwrap();
    let public = key.verifying_key().to_public_key_der().unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let actor = context("actor", "book", now);
    let repository =
        AuthorityRepository::for_configured_book(&graph, "book", public.as_bytes(), budget());
    let example: Value = serde_json::from_str(&snapshot(&key, now, None, false, false)).unwrap();
    let mut policy: Value = serde_json::from_str(example["payload"].as_str().unwrap()).unwrap();
    let mut targeted = policy["book_rules"][0].clone();
    targeted["resource_id"] = json!("restricted");
    targeted["deny"] = json!(true);
    targeted["valid_from_seconds"] = json!(now + 2);
    targeted["expires_at_seconds"] = json!(now + 4);
    policy["organisation_restrictions"] = json!({"organisation_id":"org", "rules":[targeted]});

    let revision = repository
        .activate(&actor, None, &envelope(&key, policy))
        .unwrap();
    let active = repository.load_pinned(&actor, &revision).unwrap();
    let snapshot = active.for_context(&actor).unwrap();
    let action = Action::new("post".into()).unwrap();
    let attributes = Map::new();
    let decimals = BTreeSet::new();
    let budget = EvaluationBudget {
        rules: budget().records,
        decimal_digits: budget().records,
    };
    let check = |id: &str, time: u64| {
        let resource = Resource::new("book".into(), id.into()).unwrap();
        let request = ProtectedRequest::from_executor(
            "journal",
            &resource,
            &action,
            b"journal",
            &attributes,
            &decimals,
        )
        .unwrap();
        let decision = evaluate_protected(
            &actor,
            &request,
            &snapshot,
            budget,
            (time as i64) * 1_000_000,
        )
        .unwrap();
        (decision.verdict(), decision.reason())
    };
    assert_eq!(check("restricted", now + 1), (Verdict::Permit, None));
    assert_eq!(
        check("restricted", now + 2),
        (Verdict::Deny, Some(DecisionReason::BookRestriction))
    );
    assert_eq!(check("restricted", now + 4), (Verdict::Permit, None));
    assert_eq!(check("sibling", now + 2), (Verdict::Permit, None));
}

#[test]
fn signed_suspension_and_rollback_require_independent_exact_approval() {
    use vimbai_service_security::{
        policies::lifecycle::approval::{LifecycleApproval, LIFECYCLE_APPROVAL_KIND},
        quarantine::books,
    };
    use vimbai_store::{
        journal_security::{security_authority_head_id, JournalSecurityGuard},
        Graph, SECURITY_AUTHORITY,
    };

    let graph = SqliteGraph::in_memory().unwrap();
    let signer = SigningKey::from_slice(&[54; 32]).unwrap();
    let reviewer = SigningKey::from_slice(&[55; 32]).unwrap();
    let publisher_key = signer.verifying_key().to_public_key_der().unwrap();
    let reviewer_key = reviewer.verifying_key().to_public_key_der().unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let actor = context("actor", "book", now);
    let repo = AuthorityRepository::for_configured_book(
        &graph,
        "book",
        publisher_key.as_bytes(),
        budget(),
    );
    let baseline = snapshot(&signer, now, None, false, false);
    let first = repo.activate(&actor, None, &baseline).unwrap();
    let proposed = |content: &str, previous: &str, lifecycle: Value| {
        let content: Value = serde_json::from_str(content).unwrap();
        let mut document: Value =
            serde_json::from_str(content["payload"].as_str().unwrap()).unwrap();
        document["previous_revision"] = json!(previous);
        document["lifecycle"] = lifecycle;
        envelope(&signer, document)
    };
    let approve = |key: &SigningKey, named_reviewer: &str, previous: &str, candidate: &str| {
        let candidate: Value = serde_json::from_str(candidate).unwrap();
        envelope(
            key,
            json!({
                "kind": LIFECYCLE_APPROVAL_KIND, "book_id": "book", "organisation_id": "org",
                "publisher_id": "actor", "reviewer_id": named_reviewer, "current_revision": previous,
                "candidate_revision": vimbai_common::hash::sha256_hex(candidate["payload"].as_str().unwrap().as_bytes()),
                "issued_at": now, "expires_at": now + 60,
            }),
        )
    };
    let publish = |previous: &str, candidate: &str, proof: &str| {
        repo.activate_lifecycle(
            &actor,
            previous,
            candidate,
            LifecycleApproval {
                public_key_spki: reviewer_key.as_bytes(),
                signed_envelope: proof,
                document_bytes: budget().envelope_bytes,
            },
        )
    };
    let suspend = proposed(&baseline, &first, json!({"action":"suspend"}));
    assert!(repo.activate(&actor, Some(&first), &suspend).is_err());
    let self_approval = approve(&reviewer, "actor", &first, &suspend);
    assert!(publish(&first, &suspend, &self_approval).is_err());
    let shared_key_approval = approve(&signer, "reviewer", &first, &suspend);
    assert!(repo
        .activate_lifecycle(
            &actor,
            &first,
            &suspend,
            LifecycleApproval {
                public_key_spki: publisher_key.as_bytes(),
                signed_envelope: &shared_key_approval,
                document_bytes: budget().envelope_bytes,
            }
        )
        .is_err());

    let at = vimbai_common::clock::unix_microseconds().unwrap();
    let old_guard = JournalSecurityGuard::from_authorised_command(
        actor.scope(),
        &first,
        &vimbai_common::hash::sha256_hex(baseline.as_bytes()),
        &vimbai_common::hash::sha256_hex(b"test"),
        at,
        at + 60_000_000,
        "op",
    )
    .unwrap();
    let proof = approve(&reviewer, "reviewer", &first, &suspend);
    let approval = |signed_envelope| LifecycleApproval {
        public_key_spki: reviewer_key.as_bytes(),
        signed_envelope,
        document_bytes: budget().envelope_bytes,
    };
    assert!(matches!(
        books::release(&repo, &actor, &first, &suspend, approval(&proof)),
        Err(StoreError::Forbidden(_)),
    ));
    assert!(repo.load_pinned(&actor, &first).is_ok());
    let stopped = books::quarantine(&repo, &actor, &first, &suspend, approval(&proof)).unwrap();
    assert_eq!(publish(&first, &suspend, &proof).unwrap(), stopped);
    assert!(matches!(
        repo.load_pinned(&actor, &stopped),
        Err(StoreError::Forbidden(_))
    ));
    assert!(matches!(
        graph.store_recover_protected_journal(actor.scope(), &old_guard),
        Err(StoreError::Forbidden(_))
    ));
    let records = Records::new(&graph, SECURITY_AUTHORITY);
    let head_id = security_authority_head_id("book");
    assert!(matches!(
        records.delete(actor.scope(), &head_id),
        Err(StoreError::Forbidden(_))
    ));
    assert!(matches!(
        records.update(actor.scope(), &head_id, &json!({"suspended":false})),
        Err(StoreError::Forbidden(_))
    ));
    let ordinary = snapshot(&signer, now, Some(&stopped), false, false);
    assert!(repo.activate(&actor, Some(&stopped), &ordinary).is_err());

    let resume = proposed(&baseline, &stopped, json!({"action":"resume"}));
    assert!(publish(&stopped, &resume, &proof).is_err());
    let proof = approve(&reviewer, "reviewer", &stopped, &resume);
    assert!(matches!(
        books::quarantine(&repo, &actor, &stopped, &resume, approval(&proof)),
        Err(StoreError::Forbidden(_)),
    ));
    let resumed = books::release(&repo, &actor, &stopped, &resume, approval(&proof)).unwrap();
    assert!(repo.load_pinned(&actor, &resumed).is_ok());
    let restrictive = snapshot(&signer, now, Some(&resumed), true, false);
    let second = repo.activate(&actor, Some(&resumed), &restrictive).unwrap();

    let wrong = proposed(
        &restrictive,
        &second,
        json!({"action":"rollback", "target_revision":first}),
    );
    let proof = approve(&reviewer, "reviewer", &second, &wrong);
    assert!(publish(&second, &wrong, &proof).is_err());
    let rollback = proposed(
        &baseline,
        &second,
        json!({"action":"rollback", "target_revision":first}),
    );
    let proof = approve(&reviewer, "reviewer", &second, &rollback);
    let restored = publish(&second, &rollback, &proof).unwrap();
    assert_ne!(restored, first);
    assert!(repo.load_pinned(&actor, &restored).is_ok());
    let archive = Records::new(&graph, SECURITY_AUTHORITY_REVISION);
    assert_eq!(
        archive.get(actor.scope(), &stopped).unwrap()["successor"],
        resumed
    );
    assert_eq!(
        archive.get(actor.scope(), &second).unwrap()["successor"],
        restored
    );
}

#[test]
fn organisation_key_rosters_preserve_book_isolation_and_retention() {
    use vimbai_service_security::key_policy::{
        lifecycle::destruction_requirements::RetentionInventory,
        organisation_keys::OrganisationKeys,
    };

    let a = SigningKey::from_slice(&[86; 32]).unwrap();
    let b = SigningKey::from_slice(&[87; 32]).unwrap();
    let domain = |book: &str, org: &str| KeyDomain::new(book.into(), Some(org.into())).unwrap();
    let roster = |book: &str, org: &str, key: &SigningKey| {
        let key = configured_key(
            key,
            KeyLifetime {
                not_before: 10,
                publish_until: 20,
                verify_until: 40,
            },
            Some(30),
        );
        BookKeys::from_trusted_configuration(domain(book, org), [key]).unwrap()
    };
    assert!(OrganisationKeys::from_trusted_configuration(
        "org".into(),
        [roster("one", "org", &a), roster("two", "org", &a)],
    )
    .is_err());
    assert!(OrganisationKeys::from_trusted_configuration(
        "org".into(),
        [roster("one", "foreign", &a)]
    )
    .is_err());
    let keys = OrganisationKeys::from_trusted_configuration(
        "org".into(),
        [roster("one", "org", &a), roster("two", "org", &b)],
    )
    .unwrap();
    assert!(keys.for_book(&domain("one", "foreign")).is_err());
    assert!(keys.for_book(&domain("one", "org")).is_ok());
    let held = keys.for_book(&domain("one", "org")).unwrap();
    let key = configured_key(
        &a,
        KeyLifetime {
            not_before: 10,
            publish_until: 20,
            verify_until: 40,
        },
        Some(30),
    );
    let pinned = [key.id()];
    assert!(held
        .require_destruction_eligibility(
            key.id(),
            RetentionInventory {
                required_verification_keys: &[],
                provider_retention_until: 40,
            },
            30
        )
        .is_err());
    assert!(held
        .require_destruction_eligibility(
            key.id(),
            RetentionInventory {
                required_verification_keys: &pinned,
                provider_retention_until: 50,
            },
            50
        )
        .is_err());
    assert!(held
        .require_destruction_eligibility(
            key.id(),
            RetentionInventory {
                required_verification_keys: &[],
                provider_retention_until: 50,
            },
            50
        )
        .is_ok());
}

#[test]
fn signed_preview_flags_expanded_journal_access_and_removed_step_up() {
    use vimbai_service_security::{
        policies::simulation::scenarios::{Scenario, ScenarioBudget},
        risk::{Indicator, Severity},
    };

    let graph = SqliteGraph::in_memory().unwrap();
    let key = SigningKey::from_slice(&[57; 32]).unwrap();
    let public = key.verifying_key().to_public_key_der().unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let actor = context("actor", "book", now);
    let repository =
        AuthorityRepository::for_configured_book(&graph, "book", public.as_bytes(), budget());
    let current = repository
        .activate(&actor, None, &snapshot(&key, now, None, false, true))
        .unwrap();
    let next = snapshot(&key, now, Some(&current), false, false);
    let resource = Resource::new("book".into(), "private-journal-id".into()).unwrap();
    let action = Action::new("post".into()).unwrap();
    let attributes = Map::from_iter([("mfa_verified".into(), json!(true))]);
    let decimals = BTreeSet::new();
    let request = ProtectedRequest::from_executor(
        "journal",
        &resource,
        &action,
        b"sensitive-journal-command",
        &attributes,
        &decimals,
    )
    .unwrap();
    let scenarios = [Scenario {
        label: "posting",
        context: &actor,
        request: &request,
    }];
    let scope = ScenarioBudget {
        max_scenarios: NonZeroUsize::MIN,
        max_command_and_label_bytes: NonZeroUsize::new(128).unwrap(),
    };
    let report = repository
        .compare_successor(
            &actor,
            &current,
            &next,
            &scenarios,
            scope,
            EvaluationBudget {
                rules: budget().records,
                decimal_digits: budget().records,
            },
        )
        .unwrap();

    let outcome = &report.scenarios()[0];
    assert_eq!(outcome.before.verdict, Verdict::StepUpRequired);
    assert_eq!(outcome.after.verdict, Verdict::Permit);
    assert_eq!(outcome.risk.severity(), Severity::PriorityReview);
    assert_eq!(
        outcome.risk.indicators(),
        &[
            Indicator::NewlyPermittedAccess,
            Indicator::FinancialMutationExpanded,
            Indicator::StepUpRemoved,
            Indicator::NewlyPermittedWithoutMfa,
            Indicator::NewlyPermittedWithoutDeviceEvidence,
        ]
    );
    let fingerprint = report.review_fingerprint().unwrap();
    assert_eq!(fingerprint.len(), 64);
    assert_eq!(fingerprint, report.review_fingerprint().unwrap());
    let serialized = serde_json::to_string(&report).unwrap();
    for secret in [
        "private-journal-id",
        "sensitive-journal-command",
        "mfa_verified",
    ] {
        assert!(!serialized.contains(secret));
    }
    assert!(repository.load_pinned(&actor, &current).is_ok());
    assert!(Records::new(&graph, SECURITY_AUTHORITY_REVISION)
        .list(actor.scope(), 2)
        .unwrap()
        .is_empty());
}

#[test]
fn signed_snapshot_budget_counts_nested_permission_and_inheritance_entries() {
    let graph = SqliteGraph::in_memory().unwrap();
    let key = SigningKey::from_slice(&[58; 32]).unwrap();
    let public = key.verifying_key().to_public_key_der().unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let actor = context("actor", "book", now);
    let make_repository = |records| {
        AuthorityRepository::for_configured_book(
            &graph,
            "book",
            public.as_bytes(),
            SnapshotBudget {
                records: NonZeroUsize::new(records).unwrap(),
                ..budget()
            },
        )
    };
    let base = snapshot(&key, now, None, false, false);
    let base: Value = serde_json::from_str(&base).unwrap();
    let mut policy: Value = serde_json::from_str(base["payload"].as_str().unwrap()).unwrap();
    policy["roles"][0]["inherits"] = json!(["parent"]);
    policy["roles"]
        .as_array_mut()
        .unwrap()
        .push(json!(vimbai_rbac::Role::new(
            "parent",
            "org",
            "parent",
            &["journal:read"]
        )));
    let signed = envelope(&key, policy);
    // Four outer records plus one relationship and two permission patterns.
    assert!(matches!(
        make_repository(6).activate(&actor, None, &signed),
        Err(StoreError::Invalid(_)),
    ));
    let repository = make_repository(7);
    let revision = repository.activate(&actor, None, &signed).unwrap();
    assert!(repository.load_pinned(&actor, &revision).is_ok());
    assert!(make_repository(6).load_pinned(&actor, &revision).is_err());
}

#[test]
fn containment_is_scoped_and_checks_exact_canonical_commands() {
    use vimbai_service_security::ledger_security::contract::authorise_manual_journal;

    let graph = SqliteGraph::in_memory().unwrap();
    let signing = SigningKey::from_slice(&[64; 32]).unwrap();
    let public = signing.verifying_key().to_public_key_der().unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let actor = context("actor", "book", now);
    let repo =
        AuthorityRepository::for_configured_book(&graph, "book", public.as_bytes(), budget());
    let from: Value = serde_json::from_str(&snapshot(&signing, now, None, false, false)).unwrap();
    let mut document: Value = serde_json::from_str(from["payload"].as_str().unwrap()).unwrap();

    document["containment"] = json!({"suspended_organisation":"foreign"});
    assert!(repo
        .activate(&actor, None, &envelope(&signing, document.clone()))
        .is_err());

    let stopped_command = b"journal command held for review";
    document["containment"] = json!({
        "identities": ["other-actor"],
        "transactions": [vimbai_common::hash::sha256_hex(stopped_command)],
    });
    let currently = repo
        .activate(&actor, None, &envelope(&signing, document.clone()))
        .unwrap();
    let authority = repo.load_pinned(&actor, &currently).unwrap();
    assert!(authority
        .for_context(&context("other-actor", "book", now))
        .is_err());

    let resource = Resource::new("book".into(), "manual-journal".into()).unwrap();
    let action = Action::new("post".into()).unwrap();
    let attributes = Map::new();
    let decimals = BTreeSet::new();
    let admit = |canonical| {
        let request = ProtectedRequest::from_executor(
            "journal",
            &resource,
            &action,
            canonical,
            &attributes,
            &decimals,
        )
        .unwrap();
        authorise_manual_journal(
            &actor,
            &request,
            &authority,
            EvaluationBudget {
                rules: budget().records,
                decimal_digits: budget().records,
            },
            "op",
        )
    };
    assert!(
        matches!(admit(stopped_command), Err(StoreError::Forbidden(code)) if code == "security.quarantine.transaction")
    );
    assert!(matches!(
        admit(b"different journal"),
        Err(StoreError::Forbidden(code)) if code == "hosted protected journals require durable admission",
    ));

    document["previous_revision"] = json!(currently);
    document["containment"]["suspended_organisation"] = json!("org");
    let revision = repo
        .activate(&actor, Some(&currently), &envelope(&signing, document))
        .unwrap();
    let stopped = repo.load_pinned(&actor, &revision).unwrap();
    assert!(
        matches!(stopped.for_context(&actor), Err(StoreError::Forbidden(code)) if code == "security.quarantine.organisation")
    );
}
