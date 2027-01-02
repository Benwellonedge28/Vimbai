//! Domain conformance (DOMAIN-CONFORMANCE-TESTS): all twenty profiles from `docs/universal_domains` run through the
//! one neutral engine. Each profile is only data here: fact schemas and a treatment package. Every profile is checked
//! for the same things (two unrelated producers get the same decision, a duplicate delivery posts once, a pinned replay
//! repeats the old decision, missing evidence defers and a caller outside the scope is refused) and then for its own
//! acceptance line. A producer the engine was built without is added at run time, and the engine's source is checked
//! for any industry name.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use vimbai_common::Money;

use super::dimensions::{total, Hierarchy};
use super::engine::{Caller, Decision, Engine, Outcome};
use super::fact_contract::{FactSchema, SchemaRegistry, UnitKind};
use super::treatments::{PostingRule, Predicate, Registry, Treatment, CONTRACT_VERSION};
use crate::facts::business_fact::{BusinessFact, Quantity};
use crate::facts::types::FactKind;

fn schema(kind: &str, quantities: &[(&str, &str)]) -> FactSchema {
    FactSchema {
        semantic: kind.into(),
        version: 1,
        quantities: quantities
            .iter()
            .map(|(name, unit)| {
                (
                    (*name).to_owned(),
                    if *unit == "$" {
                        UnitKind::Currency
                    } else {
                        UnitKind::Unit((*unit).to_owned())
                    },
                )
            })
            .collect(),
    }
}

fn treatment(
    id: &str,
    kind: &str,
    evidence: &[&str],
    postings: &[(&str, &str, &str)],
) -> Treatment {
    Treatment {
        id: id.into(),
        version: 1,
        package: "profile".into(),
        contract_version: CONTRACT_VERSION,
        applies: Predicate {
            fact_kind: kind.into(),
            ..Predicate::default()
        },
        evidence: evidence.iter().map(|kind| (*kind).to_owned()).collect(),
        precedence: 1,
        calculation: None,
        postings: postings
            .iter()
            .map(|(quantity, debit, credit)| PostingRule {
                quantity: (*quantity).into(),
                debit: (*debit).into(),
                credit: (*credit).into(),
            })
            .collect(),
        disclosures: vec![],
        reconciles_to: None,
        ceilings: vec![],
        carries: vec![],
    }
}

fn fact(
    kind: &str,
    quantities: &[(&str, &str, &str)],
    evidence: &[&str],
    extensions: Value,
) -> BusinessFact {
    BusinessFact {
        id: format!("{kind}-1"),
        edition: 1,
        schema_version: 1,
        producer: "producer-a".into(),
        scope: "book-x/unit".into(),
        kind: FactKind::parse(kind),
        effective_on: "2027-01-02".into(),
        recorded_at: "2027-01-02T09:00:00Z".into(),
        quantities: quantities
            .iter()
            .map(|(name, amount, unit)| Quantity {
                name: (*name).into(),
                amount: (*amount).into(),
                unit: (*unit).into(),
            })
            .collect(),
        evidence: evidence.iter().map(|kind| (*kind).to_owned()).collect(),
        mandatory_semantics: vec![],
        extensions,
        corrects: None,
    }
}

struct Profile {
    name: &'static str,
    schemas: Vec<FactSchema>,
    treatments: Vec<Treatment>,
    fact: BusinessFact,
    check: fn(&mut Engine, &Caller),
}

fn engine_for(profile: &Profile) -> Engine {
    let mut schemas = SchemaRegistry::default();
    for schema in &profile.schemas {
        schemas.register(schema.clone());
    }
    let mut registry = Registry::default();
    registry.authorise_package("profile");
    for treatment in &profile.treatments {
        registry
            .register(treatment.clone())
            .unwrap_or_else(|error| panic!("{}: {error}", profile.name));
    }
    let mut engine = Engine::new(schemas, registry, "policy-1");
    // The allocation owner's answer for a 600.00 bundle: device and service parts that reconcile to the price.
    engine.provide_calculation(
        "allocation",
        Box::new(|_| {
            Ok(vec![
                ("device_part".into(), Money::parse("450.00").unwrap()),
                ("service_part".into(), Money::parse("150.00").unwrap()),
            ])
        }),
    );
    engine
}

fn caller() -> Caller {
    Caller {
        id: "caller-one".into(),
        scopes: vec!["book-x".into()],
    }
}

fn decided(outcome: Outcome) -> Decision {
    match outcome {
        Outcome::Decided(decision) => decision,
        other => panic!("expected a decision, got {other:?}"),
    }
}

fn classes(decision: &Decision) -> Vec<&str> {
    decision
        .effects
        .iter()
        .flat_map(|effect| [effect.debit.as_str(), effect.credit.as_str()])
        .collect()
}

fn money(text: &str) -> Money {
    Money::parse(text).unwrap()
}

fn profiles() -> Vec<Profile> {
    vec![
        Profile {
            name: "agriculture",
            schemas: vec![schema("harvest", &[("carrying", "$"), ("produce", "kg")])],
            treatments: vec![treatment(
                "harvest-transfer",
                "harvest",
                &["harvest"],
                &[("carrying", "produce_inventory", "biological_asset")],
            )],
            fact: fact(
                "harvest",
                &[("carrying", "400.00", "USD"), ("produce", "900", "kg")],
                &["harvest:field-3"],
                Value::Null,
            ),
            check: |engine, caller| {
                let harvest = fact(
                    "harvest",
                    &[("carrying", "400.00", "USD")],
                    &["harvest:field-3"],
                    Value::Null,
                );
                let decision = decided(engine.process(caller, &harvest, "harvest-op", None));
                assert!(
                    classes(&decision).contains(&"biological_asset"),
                    "the harvest moves the asset, it does not recognise a new one"
                );
                assert!(matches!(
                    engine.process(caller, &harvest, "harvest-op-again", None),
                    Outcome::Rejected { .. }
                ));
            },
        },
        Profile {
            name: "banking",
            schemas: vec![schema(
                "instrument",
                &[("principal", "$"), ("fair_value", "$")],
            )],
            treatments: vec![treatment(
                "instrument-initial",
                "instrument",
                &["terms"],
                &[("principal", "loans", "cash")],
            )],
            fact: fact(
                "instrument",
                &[("principal", "1000.00", "USD")],
                &["terms:loan-9"],
                Value::Null,
            ),
            check: |engine, caller| {
                let mut revalue = treatment(
                    "instrument-fair-value",
                    "instrument",
                    &["terms"],
                    &[("fair_value", "loans", "revaluation_reserve")],
                );
                revalue.applies.attributes = vec![("model".into(), "fair_value".into())];
                revalue.precedence = 2;
                engine.treatments.register(revalue).unwrap();
                let unvalued = fact(
                    "instrument",
                    &[("principal", "1000.00", "USD")],
                    &["terms:loan-10"],
                    json!({"attributes": {"model": "fair_value"}}),
                );
                assert_eq!(
                    engine.process(caller, &unvalued, "bank-op", None),
                    Outcome::Deferred {
                        missing: vec!["fair_value".into()]
                    }
                );
            },
        },
        Profile {
            name: "construction",
            schemas: vec![
                schema("billing", &[("amount", "$")]),
                schema("progress", &[("earned", "$")]),
            ],
            treatments: vec![
                treatment(
                    "contract-billing",
                    "billing",
                    &["invoice"],
                    &[("amount", "receivable", "contract_liability")],
                ),
                treatment(
                    "contract-progress",
                    "progress",
                    &["progress"],
                    &[("earned", "contract_liability", "revenue")],
                ),
            ],
            fact: fact(
                "billing",
                &[("amount", "5000.00", "USD")],
                &["invoice:7"],
                Value::Null,
            ),
            check: |engine, caller| {
                let billing = decided(engine.decide(
                    caller,
                    &fact(
                        "billing",
                        &[("amount", "5000.00", "USD")],
                        &["invoice:8"],
                        Value::Null,
                    ),
                    None,
                ));
                assert!(
                    !classes(&billing).contains(&"revenue"),
                    "billing alone does not make revenue"
                );
                let unsupported = fact(
                    "progress",
                    &[("earned", "2000.00", "USD")],
                    &["claim:1"],
                    Value::Null,
                );
                assert!(matches!(
                    engine.decide(caller, &unsupported, None),
                    Outcome::Deferred { .. }
                ));
            },
        },
        Profile {
            name: "education",
            schemas: vec![
                schema("fee", &[("amount", "$")]),
                schema("teaching", &[("earned", "$")]),
            ],
            treatments: vec![
                treatment(
                    "advance-fee",
                    "fee",
                    &["enrolment"],
                    &[("amount", "cash", "deferred_income")],
                ),
                treatment(
                    "fee-earned",
                    "teaching",
                    &["delivery"],
                    &[("earned", "deferred_income", "revenue")],
                ),
            ],
            fact: fact(
                "fee",
                &[("amount", "900.00", "EUR")],
                &["enrolment:term-1"],
                Value::Null,
            ),
            check: |engine, caller| {
                let fee = decided(engine.decide(
                    caller,
                    &fact(
                        "fee",
                        &[("amount", "900.00", "EUR")],
                        &["enrolment:term-2"],
                        Value::Null,
                    ),
                    None,
                ));
                assert!(
                    !classes(&fee).contains(&"revenue"),
                    "an advance fee is not earned yet"
                );
            },
        },
        Profile {
            name: "energy",
            schemas: vec![schema("delivery", &[("value", "$"), ("output", "MWh")])],
            treatments: vec![treatment(
                "energy-delivered",
                "delivery",
                &["meter"],
                &[("value", "receivable", "revenue")],
            )],
            fact: fact(
                "delivery",
                &[("value", "320.00", "USD"), ("output", "4", "MWh")],
                &["meter:read-1"],
                Value::Null,
            ),
            check: |engine, caller| {
                let mut misread = treatment(
                    "output-as-revenue",
                    "delivery",
                    &["meter"],
                    &[("output", "receivable", "revenue")],
                );
                misread.precedence = 9;
                engine.treatments.register(misread).unwrap();
                let generated = fact(
                    "delivery",
                    &[("value", "320.00", "USD"), ("output", "4", "MWh")],
                    &["meter:read-2"],
                    Value::Null,
                );
                assert!(
                    matches!(engine.decide(caller, &generated, None), Outcome::Rejected { reason } if reason.contains("not an amount of money"))
                );
            },
        },
        Profile {
            name: "government",
            schemas: vec![
                schema("appropriation", &[("authority", "$")]),
                schema("grant", &[("amount", "$")]),
            ],
            treatments: vec![
                Treatment {
                    disclosures: vec!["budget authority".into()],
                    ..treatment("appropriation", "appropriation", &["act"], &[])
                },
                treatment(
                    "grant-received",
                    "grant",
                    &["receipt"],
                    &[("amount", "cash", "revenue")],
                ),
            ],
            fact: fact(
                "grant",
                &[("amount", "10000.00", "USD")],
                &["receipt:g-1"],
                Value::Null,
            ),
            check: |engine, caller| {
                let appropriation = decided(engine.decide(
                    caller,
                    &fact(
                        "appropriation",
                        &[("authority", "50000.00", "USD")],
                        &["act:2027"],
                        Value::Null,
                    ),
                    None,
                ));
                assert!(
                    appropriation.effects.is_empty(),
                    "an appropriation is authority, not revenue"
                );
                assert_eq!(
                    appropriation.disclosures,
                    vec!["budget authority".to_string()]
                );
            },
        },
        Profile {
            name: "healthcare",
            schemas: vec![schema("service", &[("charge", "$")])],
            treatments: vec![treatment(
                "service-revenue",
                "service",
                &["performed"],
                &[("charge", "receivable", "revenue")],
            )],
            fact: fact(
                "service",
                &[("charge", "150.00", "USD")],
                &["performed:visit-1"],
                Value::Null,
            ),
            check: |engine, caller| {
                let booked = fact(
                    "service",
                    &[("charge", "150.00", "USD")],
                    &["booking:visit-2"],
                    Value::Null,
                );
                assert_eq!(
                    engine.decide(caller, &booked, None),
                    Outcome::Deferred {
                        missing: vec!["performed".into()]
                    }
                );
            },
        },
        Profile {
            name: "hospitality",
            schemas: vec![
                schema("deposit", &[("amount", "$")]),
                schema("stay", &[("earned", "$")]),
            ],
            treatments: vec![
                treatment(
                    "deposit-held",
                    "deposit",
                    &["booking"],
                    &[("amount", "cash", "deposit_liability")],
                ),
                treatment(
                    "stay-completed",
                    "stay",
                    &["completion"],
                    &[("earned", "deposit_liability", "revenue")],
                ),
            ],
            fact: fact(
                "deposit",
                &[("amount", "200.00", "USD")],
                &["booking:room-4"],
                Value::Null,
            ),
            check: |engine, caller| {
                let deposit = decided(engine.decide(
                    caller,
                    &fact(
                        "deposit",
                        &[("amount", "200.00", "USD")],
                        &["booking:room-5"],
                        Value::Null,
                    ),
                    None,
                ));
                assert!(
                    classes(&deposit).contains(&"deposit_liability")
                        && !classes(&deposit).contains(&"revenue")
                );
            },
        },
        Profile {
            name: "households",
            schemas: vec![schema("shared_expense", &[("amount", "$")])],
            treatments: vec![Treatment {
                carries: vec!["member".into()],
                ..treatment(
                    "shared-expense",
                    "shared_expense",
                    &["receipt"],
                    &[("amount", "expense", "cash")],
                )
            }],
            fact: fact(
                "shared_expense",
                &[("amount", "60.00", "USD")],
                &["receipt:groceries"],
                json!({"dimensions": {"member": "alice"}}),
            ),
            check: |_, _| {
                let household = Hierarchy {
                    dimension: "member".into(),
                    version: "h1".into(),
                    parents: BTreeMap::from([
                        ("household".into(), None),
                        ("alice".into(), Some("household".into())),
                        ("bob".into(), Some("household".into())),
                    ]),
                };
                let amounts = [("alice", money("60.00")), ("bob", money("40.00"))];
                assert!(
                    total(&household, &amounts, &["household", "alice"]).is_err(),
                    "a shared expense is not counted twice"
                );
                assert_eq!(
                    total(&household, &amounts, &["household"]).unwrap(),
                    money("100.00")
                );
            },
        },
        Profile {
            name: "insurance",
            schemas: vec![schema("contract_group", &[("liability", "$")])],
            treatments: vec![treatment(
                "contract-liability",
                "contract_group",
                &["calculation"],
                &[("liability", "insurance_expense", "insurance_liability")],
            )],
            fact: fact(
                "contract_group",
                &[("liability", "7300.00", "USD")],
                &["calculation:actuarial-run-7"],
                Value::Null,
            ),
            check: |engine, caller| {
                let group = fact(
                    "contract_group",
                    &[("liability", "7300.00", "USD")],
                    &["calculation:actuarial-run-8"],
                    Value::Null,
                );
                let decision = decided(engine.decide(caller, &group, None));
                assert_eq!(
                    decision.calculation_refs,
                    vec!["calculation:actuarial-run-8".to_string()],
                    "the actuarial result is referenced"
                );
                assert_eq!(
                    decision.effects[0].amount,
                    money("7300.00"),
                    "and used as supplied, not recomputed"
                );
            },
        },
        Profile {
            name: "manufacturing",
            schemas: vec![schema(
                "production",
                &[("carrying", "$"), ("units", "each")],
            )],
            treatments: vec![treatment(
                "production-transfer",
                "production",
                &["completion"],
                &[("carrying", "finished_goods", "work_in_progress")],
            )],
            fact: fact(
                "production",
                &[("carrying", "1240.50", "USD"), ("units", "30", "each")],
                &["completion:batch-2"],
                Value::Null,
            ),
            check: |engine, caller| {
                let batch = fact(
                    "production",
                    &[("carrying", "1240.50", "USD")],
                    &["completion:batch-3"],
                    Value::Null,
                );
                let decision = decided(engine.decide(caller, &batch, None));
                assert_eq!(decision.effects.len(), 1);
                assert_eq!(
                    decision.effects[0].amount,
                    money("1240.50"),
                    "the transfer keeps the carrying amount"
                );
            },
        },
        Profile {
            name: "mining",
            schemas: vec![
                schema("extraction", &[("cost", "$"), ("volume", "t")]),
                schema("restoration", &[("estimate", "$")]),
            ],
            treatments: vec![
                treatment(
                    "extraction-cost",
                    "extraction",
                    &["survey"],
                    &[("cost", "ore_inventory", "extraction_costs")],
                ),
                treatment(
                    "restoration-provision",
                    "restoration",
                    &["obligation"],
                    &[("estimate", "mine_asset", "restoration_provision")],
                ),
            ],
            fact: fact(
                "extraction",
                &[("cost", "800.00", "USD"), ("volume", "120", "t")],
                &["survey:pit-1"],
                Value::Null,
            ),
            check: |engine, caller| {
                let extraction = decided(engine.decide(
                    caller,
                    &fact(
                        "extraction",
                        &[("cost", "800.00", "USD"), ("volume", "5000", "t")],
                        &["survey:pit-2"],
                        Value::Null,
                    ),
                    None,
                ));
                assert!(
                    !classes(&extraction).contains(&"restoration_provision"),
                    "volume alone makes no restoration obligation"
                );
                let guessed = fact(
                    "restoration",
                    &[("estimate", "9000.00", "USD")],
                    &["volume-model:1"],
                    Value::Null,
                );
                assert!(matches!(
                    engine.decide(caller, &guessed, None),
                    Outcome::Deferred { .. }
                ));
            },
        },
        Profile {
            name: "nonprofit",
            schemas: vec![schema("donation", &[("amount", "$")])],
            treatments: vec![Treatment {
                carries: vec!["restriction".into()],
                ..treatment(
                    "donation",
                    "donation",
                    &["gift"],
                    &[("amount", "cash", "donations_income")],
                )
            }],
            fact: fact(
                "donation",
                &[("amount", "2500.00", "USD")],
                &["gift:donor-5"],
                json!({"dimensions": {"restriction": "school-meals"}}),
            ),
            check: |engine, caller| {
                let gift = fact(
                    "donation",
                    &[("amount", "2500.00", "USD")],
                    &["gift:donor-6"],
                    json!({"dimensions": {"restriction": "school-meals"}}),
                );
                let decision = decided(engine.decide(caller, &gift, None));
                assert_eq!(
                    decision.effects[0].dimensions,
                    vec![("restriction".to_string(), "school-meals".to_string())]
                );
                let untagged = fact(
                    "donation",
                    &[("amount", "2500.00", "USD")],
                    &["gift:donor-7"],
                    Value::Null,
                );
                assert_eq!(
                    engine.decide(caller, &untagged, None),
                    Outcome::Deferred {
                        missing: vec!["restriction".into()]
                    }
                );
            },
        },
        Profile {
            name: "personal",
            schemas: vec![schema("transfer", &[("amount", "$")])],
            treatments: vec![Treatment {
                applies: Predicate {
                    fact_kind: "transfer".into(),
                    attributes: vec![("between".into(), "own_accounts".into())],
                    ..Predicate::default()
                },
                ..treatment(
                    "own-transfer",
                    "transfer",
                    &["statement"],
                    &[("amount", "savings", "current_account")],
                )
            }],
            fact: fact(
                "transfer",
                &[("amount", "300.00", "GBP")],
                &["statement:jan"],
                json!({"attributes": {"between": "own_accounts"}}),
            ),
            check: |engine, caller| {
                let transfer = fact(
                    "transfer",
                    &[("amount", "300.00", "GBP")],
                    &["statement:feb"],
                    json!({"attributes": {"between": "own_accounts"}}),
                );
                let decision = decided(engine.decide(caller, &transfer, None));
                assert!(
                    !classes(&decision)
                        .iter()
                        .any(|class| class.contains("income")),
                    "moving between own accounts is not income"
                );
            },
        },
        Profile {
            name: "real estate",
            schemas: vec![schema("property", &[("cost", "$")])],
            treatments: vec![
                Treatment {
                    applies: Predicate {
                        fact_kind: "property".into(),
                        attributes: vec![("use".into(), "investment".into())],
                        ..Predicate::default()
                    },
                    ..treatment(
                        "investment-property",
                        "property",
                        &["title"],
                        &[("cost", "investment_property", "cash")],
                    )
                },
                Treatment {
                    applies: Predicate {
                        fact_kind: "property".into(),
                        attributes: vec![("use".into(), "owner_occupied".into())],
                        ..Predicate::default()
                    },
                    ..treatment(
                        "owner-occupied",
                        "property",
                        &["title"],
                        &[("cost", "property_plant", "cash")],
                    )
                },
            ],
            fact: fact(
                "property",
                &[("cost", "90000.00", "USD")],
                &["title:deed-1"],
                json!({"attributes": {"use": "investment"}}),
            ),
            check: |engine, caller| {
                let occupied = fact(
                    "property",
                    &[("cost", "90000.00", "USD")],
                    &["title:deed-2"],
                    json!({"attributes": {"use": "owner_occupied"}}),
                );
                assert!(
                    classes(&decided(engine.decide(caller, &occupied, None)))
                        .contains(&"property_plant"),
                    "classification follows use"
                );
                let unstated = fact(
                    "property",
                    &[("cost", "90000.00", "USD")],
                    &["title:deed-3"],
                    Value::Null,
                );
                assert!(matches!(
                    engine.decide(caller, &unstated, None),
                    Outcome::Rejected { .. }
                ));
            },
        },
        Profile {
            name: "retail",
            schemas: vec![schema("return", &[("refund", "$"), ("eligible", "$")])],
            treatments: vec![Treatment {
                ceilings: vec![("refund".into(), "eligible".into())],
                ..treatment(
                    "refund",
                    "return",
                    &["returned"],
                    &[("refund", "revenue_returns", "cash")],
                )
            }],
            fact: fact(
                "return",
                &[("refund", "10.00", "USD"), ("eligible", "25.00", "USD")],
                &["returned:till-3"],
                Value::Null,
            ),
            check: |engine, caller| {
                let greedy = fact(
                    "return",
                    &[("refund", "30.00", "USD"), ("eligible", "25.00", "USD")],
                    &["returned:till-4"],
                    Value::Null,
                );
                assert!(
                    matches!(
                        engine.decide(caller, &greedy, None),
                        Outcome::Rejected { .. }
                    ),
                    "a return reverses only what is eligible"
                );
            },
        },
        Profile {
            name: "technology",
            schemas: vec![schema("development", &[("amount", "$")])],
            treatments: vec![
                treatment(
                    "research-expense",
                    "development",
                    &["timesheet"],
                    &[("amount", "research_expense", "cash")],
                ),
                Treatment {
                    precedence: 2,
                    applies: Predicate {
                        fact_kind: "development".into(),
                        when_evidence: vec!["feasibility".into()],
                        ..Predicate::default()
                    },
                    ..treatment(
                        "capitalise-development",
                        "development",
                        &["timesheet"],
                        &[("amount", "intangible_asset", "cash")],
                    )
                },
            ],
            fact: fact(
                "development",
                &[("amount", "4000.00", "USD")],
                &["timesheet:sprint-1"],
                Value::Null,
            ),
            check: |engine, caller| {
                let research = fact(
                    "development",
                    &[("amount", "4000.00", "USD")],
                    &["timesheet:sprint-2"],
                    Value::Null,
                );
                assert!(
                    classes(&decided(engine.decide(caller, &research, None)))
                        .contains(&"research_expense"),
                    "research is not capitalised by default"
                );
                let feasible = fact(
                    "development",
                    &[("amount", "4000.00", "USD")],
                    &["timesheet:sprint-3", "feasibility:review-1"],
                    Value::Null,
                );
                assert!(classes(&decided(engine.decide(caller, &feasible, None)))
                    .contains(&"intangible_asset"));
            },
        },
        Profile {
            name: "telecommunications",
            schemas: vec![schema("bundle", &[("price", "$")])],
            treatments: vec![Treatment {
                calculation: Some("allocation".into()),
                reconciles_to: Some("price".into()),
                ..treatment(
                    "bundle",
                    "bundle",
                    &["contract"],
                    &[
                        ("device_part", "receivable", "device_revenue"),
                        ("service_part", "receivable", "contract_liability"),
                    ],
                )
            }],
            fact: fact(
                "bundle",
                &[("price", "600.00", "USD")],
                &["contract:c-1"],
                Value::Null,
            ),
            check: |engine, caller| {
                engine.provide_calculation(
                    "allocation",
                    Box::new(|_| {
                        Ok(vec![
                            ("device_part".into(), Money::parse("400.00").unwrap()),
                            ("service_part".into(), Money::parse("150.00").unwrap()),
                        ])
                    }),
                );
                let bundle = fact(
                    "bundle",
                    &[("price", "600.00", "USD")],
                    &["contract:c-2"],
                    Value::Null,
                );
                assert!(
                    matches!(engine.decide(caller, &bundle, None), Outcome::Rejected { reason } if reason.contains("600")),
                    "the parts must reconcile to the price"
                );
            },
        },
        Profile {
            name: "transport",
            schemas: vec![schema("maintenance", &[("cost", "$")])],
            treatments: vec![
                treatment(
                    "maintenance-expense",
                    "maintenance",
                    &["work_order"],
                    &[("cost", "maintenance_expense", "cash")],
                ),
                Treatment {
                    precedence: 2,
                    applies: Predicate {
                        fact_kind: "maintenance".into(),
                        when_evidence: vec!["enhancement".into()],
                        ..Predicate::default()
                    },
                    ..treatment(
                        "vehicle-improvement",
                        "maintenance",
                        &["work_order"],
                        &[("cost", "fleet_asset", "cash")],
                    )
                },
            ],
            fact: fact(
                "maintenance",
                &[("cost", "350.00", "USD")],
                &["work_order:bus-9"],
                Value::Null,
            ),
            check: |engine, caller| {
                let service = fact(
                    "maintenance",
                    &[("cost", "350.00", "USD")],
                    &["work_order:bus-10"],
                    Value::Null,
                );
                assert!(
                    classes(&decided(engine.decide(caller, &service, None)))
                        .contains(&"maintenance_expense"),
                    "maintenance is not capitalised by default"
                );
            },
        },
        Profile {
            name: "unknown future domains",
            schemas: vec![schema("sale", &[("consideration", "$")])],
            treatments: vec![treatment(
                "plain-sale",
                "sale",
                &["delivery"],
                &[("consideration", "receivable", "revenue")],
            )],
            fact: fact(
                "sale",
                &[("consideration", "75.00", "USD")],
                &["delivery:1"],
                Value::Null,
            ),
            check: |engine, caller| {
                engine.schemas.register(schema(
                    "offset_retired",
                    &[("value", "$"), ("tonnes", "tCO2e")],
                ));
                engine.treatments.authorise_package("newcomer");
                engine
                    .treatments
                    .register(Treatment {
                        package: "newcomer".into(),
                        ..treatment(
                            "offset-retired",
                            "offset_retired",
                            &["registry"],
                            &[("value", "offset_expense", "offset_inventory")],
                        )
                    })
                    .unwrap();
                let newcomer = fact(
                    "offset_retired",
                    &[("value", "42.00", "USD"), ("tonnes", "3", "tCO2e")],
                    &["registry:serial-77"],
                    Value::Null,
                );
                assert!(
                    matches!(engine.decide(caller, &newcomer, None), Outcome::Decided(_)),
                    "a new producer needs no engine change"
                );
                let unheard = fact("unheard_of", &[], &["x:1"], Value::Null);
                assert!(
                    matches!(
                        engine.decide(caller, &unheard, None),
                        Outcome::Rejected { .. }
                    ),
                    "an unsupported kind fails plainly"
                );
            },
        },
    ]
}

#[test]
fn there_are_twenty_profiles() {
    assert_eq!(profiles().len(), 20);
}

#[test]
fn two_unrelated_producers_get_the_same_decision() {
    for profile in profiles() {
        let engine = engine_for(&profile);
        let first = decided(engine.decide(&caller(), &profile.fact, None));
        let other_fact = BusinessFact {
            producer: "producer-b".into(),
            ..profile.fact.clone()
        };
        let other_caller = Caller {
            id: "caller-two".into(),
            scopes: vec!["book-x".into()],
        };
        let second = decided(engine.decide(&other_caller, &other_fact, None));
        assert_eq!(
            (first.treatment, first.effects),
            (second.treatment, second.effects),
            "{}",
            profile.name
        );
    }
}

#[test]
fn a_duplicate_delivery_posts_once() {
    for profile in profiles() {
        let mut engine = engine_for(&profile);
        let mut ledger: BTreeMap<String, Decision> = BTreeMap::new();
        for _ in 0..3 {
            if let Outcome::Decided(decision) =
                engine.process(&caller(), &profile.fact, "op-1", None)
            {
                ledger.insert("op-1".into(), decision);
            }
        }
        assert!(
            matches!(
                engine.process(&caller(), &profile.fact, "op-2", None),
                Outcome::Rejected { .. }
            ),
            "{}",
            profile.name
        );
        assert_eq!(ledger.len(), 1, "{}", profile.name);
    }
}

#[test]
fn a_pinned_replay_repeats_the_first_decision() {
    for profile in profiles() {
        let mut engine = engine_for(&profile);
        let first = decided(engine.process(&caller(), &profile.fact, "op-1", None));
        let mut changed = engine
            .treatments
            .pinned(&first.treatment.0, first.treatment.1)
            .unwrap()
            .clone();
        changed.version += 1;
        for rule in &mut changed.postings {
            rule.debit = format!("{}_v2", rule.debit);
        }
        engine.treatments.register(changed).unwrap();
        let pin = (first.treatment.0.as_str(), first.treatment.1);
        let replay = decided(engine.decide(&caller(), &profile.fact, Some(pin)));
        assert_eq!(replay, first, "{}", profile.name);
    }
}

#[test]
fn missing_evidence_defers_and_an_outsider_is_refused() {
    for profile in profiles() {
        let engine = engine_for(&profile);
        let mut bare = profile.fact.clone();
        bare.evidence = vec!["unrelated:0".into()];
        assert!(
            matches!(
                engine.decide(&caller(), &bare, None),
                Outcome::Deferred { .. } | Outcome::Rejected { .. }
            ),
            "{}",
            profile.name
        );
        let outsider = Caller {
            id: "outsider".into(),
            scopes: vec!["book-y".into()],
        };
        assert!(
            matches!(
                engine.decide(&outsider, &profile.fact, None),
                Outcome::Rejected { .. }
            ),
            "{}",
            profile.name
        );
    }
}

#[test]
fn each_profile_meets_its_own_acceptance_line() {
    for profile in profiles() {
        let mut engine = engine_for(&profile);
        (profile.check)(&mut engine, &caller());
    }
}

#[test]
fn the_engine_knows_no_industry() {
    let sources = [
        include_str!("engine.rs"),
        include_str!("treatments.rs"),
        include_str!("fact_contract.rs"),
        include_str!("capabilities.rs"),
        include_str!("gaps.rs"),
        include_str!("dimensions.rs"),
    ];
    let words = [
        "agricultur",
        "harvest",
        "bank",
        "construct",
        "educat",
        "energy",
        "government",
        "health",
        "hospital",
        "household",
        "insur",
        "manufactur",
        "mining",
        "nonprofit",
        "real estate",
        "retail",
        "technolog",
        "telecom",
        "transport",
    ];
    for source in sources {
        let code = source
            .split("#[cfg(test)]")
            .next()
            .unwrap_or_default()
            .to_lowercase();
        for word in words {
            assert!(!code.contains(word), "the engine mentions {word}");
        }
    }
}
