#![forbid(unsafe_code)]

use std::{collections::BTreeSet, num::NonZeroUsize, sync::Barrier};

use p256::{ecdsa::SigningKey, pkcs8::EncodePublicKey};
use serde_json::Map;
use vimbai_service_security::{
    context::{action::Action, resource::Resource},
    evaluation::{EvaluationBudget, ProtectedRequest},
    policies::{
        repositories::AuthorityRepository,
        simulation::scenarios::{Scenario, ScenarioBudget},
    },
};
use vimbai_store::{sqlite::SqliteGraph, StoreError};

#[path = "support/authority.rs"]
mod authority;
use authority::{budget, context, snapshot};

#[test]
fn concurrent_successors_cannot_both_publish_from_the_same_pin() {
    let graph = SqliteGraph::in_memory().unwrap();
    let key = SigningKey::from_slice(&[22; 32]).unwrap();
    let public = key.verifying_key().to_public_key_der().unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let actor = context("actor", "book", now);
    let repository =
        AuthorityRepository::for_configured_book(&graph, "book", public.as_bytes(), budget());
    let first = repository
        .activate(&actor, None, &snapshot(&key, now, None, false, false))
        .unwrap();
    let left = snapshot(&key, now, Some(&first), true, false);
    let right = snapshot(&key, now, Some(&first), false, true);
    let barrier = Barrier::new(2);
    let results = std::thread::scope(|scope| {
        let left = scope.spawn(|| {
            barrier.wait();
            repository.activate(&actor, Some(&first), &left)
        });
        let right = scope.spawn(|| {
            barrier.wait();
            repository.activate(&actor, Some(&first), &right)
        });
        [left.join().unwrap(), right.join().unwrap()]
    });
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    assert_eq!(
        results
            .iter()
            .filter(|result| matches!(result, Err(StoreError::Conflict(_))))
            .count(),
        1
    );
    let winning = results.into_iter().find_map(Result::ok).unwrap();
    assert!(repository.load_pinned(&actor, &winning).is_ok());

    let resource = Resource::new("book".into(), "manual-journal".into()).unwrap();
    let action = Action::new("post".into()).unwrap();
    let attributes = Map::new();
    let decimals = BTreeSet::new();
    let request = ProtectedRequest::from_executor(
        "journal",
        &resource,
        &action,
        b"journal",
        &attributes,
        &decimals,
    )
    .unwrap();
    let scenarios = [Scenario {
        label: "manual-journal",
        context: &actor,
        request: &request,
    }];
    let limits = ScenarioBudget {
        max_scenarios: NonZeroUsize::new(1).unwrap(),
        max_command_and_label_bytes: NonZeroUsize::new(64).unwrap(),
    };
    let evaluation = EvaluationBudget {
        rules: budget().records,
        decimal_digits: budget().records,
    };
    for candidate in [&left, &right] {
        assert!(matches!(
            repository.compare_successor(&actor, &first, candidate, &scenarios, limits, evaluation),
            Err(StoreError::Conflict(_))
        ));
    }
}
