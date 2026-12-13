#![forbid(unsafe_code)]
//! Book access policies and recorded simulations of those policies.
//!
//! Caller-supplied facts are synthetic. Neither a simulation response nor its
//! stored attempt confers authority or proves a real access decision.
//!
//! Behaviours kept as shipped, each pinned by a test:
//!
//! * a policy is the caller's own, replaced whole when updated (the id it was asked for wins over the one sent), and
//!   deleting one that is not the caller's answers as missing rather than as forbidden;
//! * an evaluation finds the FIRST of the caller's policies naming the resource, so two policies for one resource
//!   leave the second unreachable - as they did when the shipped service scanned a list in order;
//! * a policy that requires no roles lets anyone through that gate, a required role is satisfied by holding ANY of
//!   them, and a required clearance is a floor rather than a match: a name the scale does not know counts as the
//!   lowest level, which is why a policy's default "standard" is the same gate as "public";
//! * MFA is only checked when the policy asks for it, and the address list only bites when it has something in it;
//! * every decision is recorded - granted or refused, with the reasons joined - and the subject of the decision is
//!   not the caller, so it is stored under its own name and presented as the user it was taken about.

pub use crate::access_evidence::{
    integrity::signature_contract as receipt,
    queries::{attempts_for_user, list_attempts},
};
pub use crate::approvals as approval;

#[cfg(test)]
use std::num::NonZeroUsize;

#[cfg(test)]
use {
    serde_json::{json, Value},
    vimbai_store::{read::field, BookScope, Records},
};

pub use vimbai_store::{
    ACCESS_ATTEMPT as ATTEMPT, ACCESS_POLICY as POLICY, ACCESS_POLICY_REVISION as POLICY_ARCHIVE,
};

pub use crate::classification::CLEARANCE_LEVELS;

pub use crate::evaluation::{evaluate_access, simulate_all_applicable};
pub use crate::policies::{
    lifecycle::{
        creation::set_access_policy,
        retirement::{delete_policy, retire_policy},
        revision::replace_policy,
    },
    queries::{access_policies_held, access_policy_page},
    versioning::snapshot::policy_history,
};

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::MemoryGraph;

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    fn a_policy(graph: &MemoryGraph, payload: Value) -> Value {
        set_access_policy(graph, &scope(), &payload).expect("a policy")
    }

    #[test]
    fn a_resource_with_no_policy_is_refused_and_the_decision_kept() {
        let graph = MemoryGraph::new();
        let decided = evaluate_access(
            &graph,
            &scope(),
            &json!({"user_id": "person-1", "resource": "ledger", "timestamp": "2026-01-01T09:00:00Z"}),
        )
        .expect("a decision");
        assert_eq!(decided["granted"], json!(false));
        assert_eq!(decided["reason"], json!("No policy found for resource"));
        assert_eq!(decided["policy_id"], json!(""));
        // the subject of the decision is not the caller
        assert_eq!(decided["user_id"], json!("person-1"));
        let kept = list_attempts(&graph, &scope(), &json!({})).expect("a listing");
        assert_eq!(kept.as_array().map(|held| held.len()), Some(1));
    }

    #[test]
    fn a_required_role_is_satisfied_by_any_of_them_and_clearance_is_a_floor() {
        let graph = MemoryGraph::new();
        let policy = a_policy(
            &graph,
            json!({
                "resource": "ledger",
                "required_roles": ["clerk", "auditor"],
                "required_clearance": "internal",
                "mfa_required": false,
                "created_at": "2026-01-01T09:00:00Z"
            }),
        );
        let allowed = evaluate_access(
            &graph,
            &scope(),
            &json!({
                "user_id": "person-1",
                "resource": "ledger",
                "user_roles": ["auditor"],
                "user_clearance": "restricted",
                "timestamp": "2026-01-02T09:00:00Z"
            }),
        )
        .expect("a decision");
        assert_eq!(allowed["granted"], json!(true));
        assert_eq!(allowed["reason"], json!("Access granted"));
        assert_eq!(allowed["policy_id"], policy["id"]);

        let refused_decision = evaluate_access(
            &graph,
            &scope(),
            &json!({
                "user_id": "person-2",
                "resource": "ledger",
                "user_roles": ["clerk"],
                "user_clearance": "public",
                "timestamp": "2026-01-03T09:00:00Z"
            }),
        )
        .expect("a decision");
        assert_eq!(refused_decision["granted"], json!(false));
        assert_eq!(refused_decision["reason"], json!("Insufficient clearance"));
    }

    #[test]
    fn a_policy_that_asks_for_nothing_lets_anyone_through() {
        let graph = MemoryGraph::new();
        a_policy(
            &graph,
            json!({"resource": "catalogue", "mfa_required": false, "created_at": "2026-01-01T09:00:00Z"}),
        );
        let decided = evaluate_access(
            &graph,
            &scope(),
            &json!({"user_id": "person-1", "resource": "catalogue", "timestamp": "2026-01-02T09:00:00Z"}),
        )
        .expect("a decision");
        // no roles required, and a policy's default clearance reads as the lowest level
        assert_eq!(decided["granted"], json!(true));
    }

    #[test]
    fn mfa_and_the_address_list_bite_only_when_the_policy_asks() {
        let graph = MemoryGraph::new();
        a_policy(
            &graph,
            json!({
                "resource": "payroll",
                "mfa_required": true,
                "ip_whitelist": ["10.0.0.1"],
                "created_at": "2026-01-01T09:00:00Z"
            }),
        );
        let refused_decision = evaluate_access(
            &graph,
            &scope(),
            &json!({
                "user_id": "person-1",
                "resource": "payroll",
                "source_ip": "10.0.0.9",
                "timestamp": "2026-01-02T09:00:00Z"
            }),
        )
        .expect("a decision");
        assert_eq!(
            refused_decision["reason"],
            json!("MFA required but not verified; IP not in whitelist")
        );
        let allowed = evaluate_access(
            &graph,
            &scope(),
            &json!({
                "user_id": "person-1",
                "resource": "payroll",
                "mfa_verified": true,
                "source_ip": "10.0.0.1",
                "timestamp": "2026-01-03T09:00:00Z"
            }),
        )
        .expect("a decision");
        assert_eq!(allowed["granted"], json!(true));
    }

    #[test]
    fn the_first_policy_naming_a_resource_is_the_one_that_answers() {
        let graph = MemoryGraph::new();
        a_policy(
            &graph,
            json!({"resource": "ledger", "required_roles": ["clerk"], "mfa_required": false,
                   "created_at": "2026-01-01T09:00:00Z"}),
        );
        let second = a_policy(
            &graph,
            json!({"resource": "ledger", "required_roles": ["nobody"], "mfa_required": false,
                   "created_at": "2026-01-02T09:00:00Z"}),
        );
        let decided = evaluate_access(
            &graph,
            &scope(),
            &json!({"user_id": "person-1", "resource": "ledger", "user_roles": ["clerk"],
                    "timestamp": "2026-01-03T09:00:00Z"}),
        )
        .expect("a decision");
        // the second policy is unreachable, as it was when the shipped service scanned a list in order
        assert_eq!(decided["granted"], json!(true));
        assert_ne!(decided["policy_id"], second["id"]);
    }

    #[test]
    fn a_policy_is_replaced_whole_and_only_by_the_book_that_set_it() {
        let graph = MemoryGraph::new();
        let policy = a_policy(
            &graph,
            json!({"resource": "ledger", "required_roles": ["clerk"], "created_at": "2026-01-01T09:00:00Z"}),
        );
        let id = field(&policy, "id").to_string();
        let replaced = replace_policy(
            &graph,
            &scope(),
            &id,
            &json!({"id": "not-this-one", "resource": "payroll", "mfa_required": false}),
        )
        .expect("a replacement");
        assert_eq!(replaced["id"], json!(id));
        assert_eq!(replaced["resource"], json!("payroll"));
        // the roles that were there are gone: a replacement is whole
        assert_eq!(replaced["required_roles"], json!([]));

        assert!(replace_policy(
            &graph,
            &BookScope::new("user-2", "book-2"),
            &id,
            &json!({"resource": "payroll"})
        )
        .is_err());
        assert!(
            delete_policy(&graph, &BookScope::new("user-2", "book-2"), &id).is_err(),
            "another Book's policy answers as missing"
        );
        delete_policy(&graph, &scope(), &id).expect("a deletion");
        let left = access_policies_held(&graph, &scope()).expect("a listing");
        assert_eq!(left.as_array().map(|held| held.len()), Some(0));
    }

    #[test]
    fn decisions_are_listed_oldest_first_and_the_tail_is_what_is_asked_for() {
        let graph = MemoryGraph::new();
        for (index, stamp) in [
            "2026-01-03T09:00:00Z",
            "2026-01-01T09:00:00Z",
            "2026-01-02T09:00:00Z",
        ]
        .iter()
        .enumerate()
        {
            evaluate_access(
                &graph,
                &scope(),
                &json!({"user_id": format!("person-{index}"), "resource": "ledger", "timestamp": stamp}),
            )
            .expect("a decision");
        }
        let kept = list_attempts(&graph, &scope(), &json!({"limit": 2})).expect("a listing");
        assert_eq!(kept.as_array().map(|held| held.len()), Some(2));
        // the two latest
        assert_eq!(kept[0]["user_id"], json!("person-2"));
        assert_eq!(kept[1]["user_id"], json!("person-0"));

        let theirs =
            attempts_for_user(&graph, &scope(), "person-1", &json!({})).expect("a listing");
        assert_eq!(theirs.as_array().map(|held| held.len()), Some(1));
    }
    #[test]
    fn sqlite_selects_the_matching_policy_and_subject_outside_the_old_window() {
        let graph = vimbai_store::sqlite::SqliteGraph::in_memory().expect("sqlite");
        let book = scope();
        set_access_policy(
            &graph,
            &book,
            &json!({
                "id": "target", "resource": "payroll", "created_at": "2026-01-01",
                "required_clearance": "public", "mfa_required": false
            }),
        )
        .unwrap();
        Records::new(&graph, ATTEMPT)
            .create(
                &book,
                &json!({
                    "id": "target-attempt", "subject_user_id": "target", "timestamp": "2026-01-01"
                }),
            )
            .unwrap();
        for index in 0..1001 {
            set_access_policy(&graph, &book, &json!({
                "id": format!("policy-{index:04}"), "resource": "other", "created_at": "2026-02-01"
            })).unwrap();
            Records::new(&graph, ATTEMPT)
                .create(
                    &book,
                    &json!({
                        "id": format!("attempt-{index:04}"),
                        "subject_user_id": "other",
                        "timestamp": "2026-02-01"
                    }),
                )
                .unwrap();
        }
        let other_book = BookScope::new("user-2", "book-2");
        set_access_policy(
            &graph,
            &other_book,
            &json!({
                "id": "foreign", "resource": "payroll", "created_at": "2025-01-01"
            }),
        )
        .unwrap();
        let result = evaluate_access(
            &graph,
            &book.after("zzz"),
            &json!({
                "user_id": "simulated", "resource": "payroll"
            }),
        )
        .unwrap();
        assert_eq!(result["policy_id"], "target");
        assert_eq!(result["granted"], true);
        assert_eq!(result["authoritative"], false);
        let attempts = attempts_for_user(&graph, &scope(), "target", &json!({"limit": 1})).unwrap();
        assert_eq!(attempts[0]["id"], "target-attempt");
        assert_eq!(attempts[0]["evaluation_mode"], "simulation");
        assert_eq!(attempts[0]["policy_model"], "legacy");
        let paged =
            list_attempts(&graph, &scope().after("attempt-0999"), &json!({"limit": 1})).unwrap();
        assert_eq!(paged[0]["id"], "attempt-1000");
    }

    #[test]
    fn strict_simulation_refuses_incomplete_reads_and_unknown_policy_classification() {
        let graph = MemoryGraph::new();
        for id in ["a", "b"] {
            a_policy(
                &graph,
                json!({
                    "id": id, "resource": "ledger", "required_clearance": "public", "mfa_required": false
                }),
            );
        }
        let payload = json!({
            "user_id": "subject", "resource": "ledger", "user_clearance": "public"
        });
        let simulation = |limit| {
            simulate_all_applicable(
                &graph,
                &scope(),
                &payload,
                NonZeroUsize::new(limit).unwrap(),
            )
        };
        let error = simulation(1).unwrap_err();
        assert!(error.to_string().contains("budget exhausted"), "{error}");
        assert!(graph.held("book-1", ATTEMPT.label).is_empty());

        let complete = simulation(2).unwrap();
        assert_eq!(complete["granted"], true);
        assert_eq!(complete["authoritative"], false);
        let counts = graph.held("book-1", ATTEMPT.label).len();
        a_policy(
            &graph,
            json!({
                "id": "unknown", "resource": "ledger", "required_clearance": "typo"
            }),
        );
        let error = simulation(3).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("unknown security classification"),
            "{error}"
        );
        assert_eq!(graph.held("book-1", ATTEMPT.label).len(), counts);
    }

    #[test]
    fn transfer_preserves_a_legacy_revision_and_its_newer_simulation() {
        let source = vimbai_store::sqlite::SqliteGraph::in_memory().unwrap();
        let scope = scope();
        Records::new(&source, POLICY)
            .create(
                &scope,
                &json!({
                    "id": "policy", "resource": "original", "mfa_required": false
                }),
            )
            .unwrap();
        let active = replace_policy(
            &source,
            &scope,
            "policy",
            &json!({
                "expected_revision": "legacy", "resource": "ledger", "mfa_required": false,
            }),
        )
        .unwrap();
        evaluate_access(
            &source,
            &scope,
            &json!({"user_id": "subject", "resource": "ledger"}),
        )
        .unwrap();
        let dump = vimbai_store::dump::Dump::take(&source, 10).unwrap();
        let restored = vimbai_store::sqlite::SqliteGraph::in_memory().unwrap();
        dump.restore(&restored).unwrap();
        assert_eq!(
            access_policies_held(&restored, &scope).unwrap()[0]["revision"],
            active["revision"]
        );
        let history = policy_history(&restored, &scope, "policy", 10).unwrap();
        assert_eq!(history[0]["revision"], "legacy");
        assert_eq!(history[0]["policy"]["resource"], "original");
        assert_eq!(history[0]["successor"], active["revision"]);
        let attempts = list_attempts(&restored, &scope, &json!({})).unwrap();
        assert_eq!(attempts[0]["policy_revisions"], json!([active["revision"]]));
    }
}
