//! Distributed verification (DISTRIBUTED-VERIFICATION): partitions, retries, facts arriving out of order, stale
//! policies, recovery and incomplete reports, run across two nodes that share one ledger.

use std::collections::BTreeMap;

use vimbai_common::Money;

use super::consistency::read;
use super::contract::{decide_on_node, Envelope};
use super::reconciliation::{compare, Reconciliation};
use super::recovery::{resume, Resume};
use crate::facts::business_fact::{sample, BusinessFact};
use crate::facts::types::FactKind;
use crate::universal::engine::{Caller, Engine, Outcome};
use crate::universal::fact_contract::{FactSchema, SchemaRegistry, UnitKind};
use crate::universal::treatments::{PostingRule, Predicate, Registry, Treatment, CONTRACT_VERSION};

fn node(policy: &str) -> Engine {
    let mut schemas = SchemaRegistry::default();
    schemas.register(FactSchema {
        semantic: "sale".into(),
        version: 1,
        quantities: BTreeMap::from([("consideration".into(), UnitKind::Currency)]),
    });
    let mut registry = Registry::default();
    registry.authorise_package("core");
    registry
        .register(Treatment {
            id: "revenue".into(),
            version: 1,
            package: "core".into(),
            contract_version: CONTRACT_VERSION,
            applies: Predicate {
                fact_kind: "sale".into(),
                ..Predicate::default()
            },
            evidence: vec!["invoice".into()],
            precedence: 1,
            calculation: None,
            postings: vec![PostingRule {
                quantity: "consideration".into(),
                debit: "receivable".into(),
                credit: "revenue".into(),
            }],
            disclosures: vec![],
            reconciles_to: None,
            ceilings: vec![],
            carries: vec![],
        })
        .unwrap();
    Engine::new(schemas, registry, policy)
}

fn fact(id: &str) -> BusinessFact {
    BusinessFact {
        id: id.into(),
        evidence: vec!["invoice:1".into()],
        ..sample(FactKind::Sale)
    }
}

fn envelope(id: &str, policy: &str) -> Envelope {
    Envelope {
        scope: "book-b".into(),
        fact: fact(id),
        policy_edition: policy.into(),
        receipt: None,
    }
}

fn anyone() -> Caller {
    Caller {
        id: "a-consumer-accounting-has-never-heard-of".into(),
        scopes: vec!["book-b".into()],
    }
}

/// A shared ledger that commits an operation once.
#[derive(Default)]
struct Ledger(BTreeMap<String, String>);

impl Ledger {
    fn commit(&mut self, operation: &str) -> String {
        let next = format!("r-{}", self.0.len() + 1);
        self.0.entry(operation.to_owned()).or_insert(next).clone()
    }
}

#[test]
fn identical_pinned_facts_give_identical_decisions_on_every_node() {
    let (harare, lisbon) = (node("p1"), node("p1"));
    let a = decide_on_node(&harare, &anyone(), &envelope("f-1", "p1"));
    let b = decide_on_node(&lisbon, &anyone(), &envelope("f-1", "p1"));
    assert!(matches!(a, Outcome::Decided(_)));
    assert_eq!(a, b);
}

#[test]
fn a_node_on_a_stale_policy_refuses() {
    assert!(matches!(
        decide_on_node(&node("p1"), &anyone(), &envelope("f-1", "p2")),
        Outcome::Rejected { .. }
    ));
}

#[test]
fn partition_healing_reconciles_without_duplicate_postings() {
    let mut ledger = Ledger::default();
    let mut intents: BTreeMap<String, String> = BTreeMap::new();
    let mut harare = node("p1");
    let mut lisbon = node("p1");
    // During the partition both nodes see the same fact; the operation id comes from the fact, not the node.
    for engine in [&mut harare, &mut lisbon] {
        if let Outcome::Decided(_) = engine.process(&anyone(), &fact("f-1"), "op-f-1", None) {
            intents.insert("op-f-1".into(), "f-1".into());
        }
    }
    // Facts arrive out of order on one side.
    for id in ["f-3", "f-2"] {
        if let Outcome::Decided(_) = lisbon.process(&anyone(), &fact(id), &format!("op-{id}"), None)
        {
            intents.insert(format!("op-{id}"), id.into());
        }
    }
    // Only the first commit reached the ledger before the partition.
    let mut receipts = BTreeMap::from([("op-f-1".to_string(), ledger.commit("op-f-1"))]);
    // Healing: compare, then commit each missing intent once, however often the difference is reported.
    let mut reconciliation = Reconciliation::default();
    for _ in 0..2 {
        for difference in compare(&intents, &receipts) {
            if reconciliation.propose(&difference).is_some() {
                if let super::reconciliation::Difference::IntentWithoutReceipt(operation) =
                    difference
                {
                    receipts.insert(operation.clone(), ledger.commit(&operation));
                }
            }
        }
    }
    assert_eq!(ledger.0.len(), 3);
    assert!(compare(&intents, &receipts).is_empty());
}

#[test]
fn recovery_after_commit_does_not_repost() {
    let mut ledger = Ledger::default();
    ledger.commit("op-9");
    assert!(matches!(
        resume("op-9", |operation| ledger.0.get(operation).cloned()),
        Resume::AlreadyCommitted(_)
    ));
    assert_eq!(ledger.0.len(), 1);
}

#[test]
fn an_incomplete_report_says_so() {
    let reading = read(
        &["harare", "lisbon"],
        &[("harare", Money::parse("25.00").unwrap())],
    );
    assert!(!reading.complete);
}
