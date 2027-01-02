//! The neutral engine (UNIVERSAL-DOMAIN-DESIGN). It takes any authorised producer's fact through one contract, checks
//! who may act separately from choosing a treatment, and answers with a decision (its rationale, the fact and treatment
//! editions, the proposed effects and disclosures) or with an explicit deferred, rejected or indeterminate outcome. It
//! never invents an amount and never posts: a decision's effects go to Ledger Services as a candidate. Delivering the
//! same operation twice gives the same answer once.

use std::collections::BTreeMap;

use vimbai_common::Money;

use super::fact_contract::{SchemaRegistry, UnitKind};
use super::gaps::Gaps;
use super::treatments::{has_evidence, Registry, Selection, Treatment};
use crate::facts::business_fact::BusinessFact;

/// Who is asking, and the scopes they may act in. The engine reads nothing else about them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caller {
    pub id: String,
    pub scopes: Vec<String>,
}

impl Caller {
    pub fn may_act_in(&self, scope: &str) -> bool {
        self.scopes
            .iter()
            .any(|allowed| scope == allowed || scope.starts_with(&format!("{allowed}/")))
    }
}

/// One proposed effect: an amount moved from one class to another, with the dimensions it carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effect {
    pub debit: String,
    pub credit: String,
    pub amount: Money,
    pub currency: String,
    pub dimensions: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub fact: (String, u32),
    pub treatment: (String, u32),
    pub policy_edition: String,
    pub rationale: String,
    pub effects: Vec<Effect>,
    pub disclosures: Vec<String>,
    pub calculation_refs: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Decided(Decision),
    Deferred { missing: Vec<String> },
    Rejected { reason: String },
    Indeterminate { reason: String },
}

/// A calculation provided by its owner, named by capability. It returns named exact amounts, or why it could not.
pub type Calculation = Box<dyn Fn(&BusinessFact) -> Result<Vec<(String, Money)>, String>>;

pub struct Engine {
    pub schemas: SchemaRegistry,
    pub treatments: Registry,
    pub gaps: Gaps,
    pub policy_edition: String,
    calculations: BTreeMap<String, Calculation>,
    delivered: BTreeMap<String, (String, Outcome)>,
    decided_facts: BTreeMap<(String, String, String, u32), String>,
}

impl Engine {
    pub fn new(schemas: SchemaRegistry, treatments: Registry, policy_edition: &str) -> Engine {
        Engine {
            schemas,
            treatments,
            gaps: Gaps::default(),
            policy_edition: policy_edition.to_owned(),
            calculations: BTreeMap::new(),
            delivered: BTreeMap::new(),
            decided_facts: BTreeMap::new(),
        }
    }

    pub fn provide_calculation(&mut self, capability: &str, calculation: Calculation) {
        self.calculations.insert(capability.to_owned(), calculation);
    }

    /// Process one delivery. `pin` replays a fact under the exact treatment version it was first decided with.
    pub fn process(
        &mut self,
        caller: &Caller,
        fact: &BusinessFact,
        operation: &str,
        pin: Option<(&str, u32)>,
    ) -> Outcome {
        let fingerprint = format!("{}:{}:{:?}", fact.id, fact.edition, pin);
        if let Some((held, outcome)) = self.delivered.get(operation) {
            return if held == &fingerprint {
                outcome.clone()
            } else {
                Outcome::Rejected {
                    reason: format!("Operation {operation} was already used for different work."),
                }
            };
        }
        let identity = (
            fact.scope.clone(),
            fact.producer.clone(),
            fact.id.clone(),
            fact.edition,
        );
        if pin.is_none() {
            if let Some(earlier) = self.decided_facts.get(&identity) {
                return Outcome::Rejected {
                    reason: format!(
                        "This edition of the fact was already decided under operation {earlier}."
                    ),
                };
            }
        }
        let outcome = self.decide(caller, fact, pin);
        if pin.is_none() && matches!(outcome, Outcome::Decided(_)) {
            self.decided_facts.insert(identity, operation.to_owned());
        }
        // A deferred or indeterminate answer is not remembered, so the same operation can succeed once the evidence or
        // dependency arrives.
        if matches!(outcome, Outcome::Decided(_) | Outcome::Rejected { .. }) {
            self.delivered
                .insert(operation.to_owned(), (fingerprint, outcome.clone()));
        }
        outcome
    }

    /// The answer for a fact without remembering a delivery: used by simulations, which never post.
    pub fn decide(
        &self,
        caller: &Caller,
        fact: &BusinessFact,
        pin: Option<(&str, u32)>,
    ) -> Outcome {
        if !caller.may_act_in(&fact.scope) {
            return Outcome::Rejected {
                reason: format!("This caller may not act in {}.", fact.scope),
            };
        }
        let schema = match self.schemas.validate(fact) {
            Ok(schema) => schema,
            Err(reason) => return Outcome::Rejected { reason },
        };
        let treatment: &Treatment = match pin {
            Some((id, version)) => match self.treatments.pinned(id, version) {
                Some(treatment) => treatment,
                None => {
                    return Outcome::Rejected {
                        reason: format!("Treatment {id} version {version} is not known."),
                    }
                }
            },
            None => match self.treatments.select(fact) {
                Selection::One(treatment) => treatment,
                Selection::None => {
                    return Outcome::Rejected {
                        reason: format!(
                            "No treatment is registered for a {} like this one.",
                            fact.kind.name()
                        ),
                    };
                }
                Selection::Ambiguous(names) => {
                    return Outcome::Indeterminate {
                        reason: format!(
                            "More than one treatment applies equally: {}.",
                            names.join(", ")
                        ),
                    };
                }
            },
        };
        if let Some(gap) = self.gaps.blocking(&treatment.id) {
            return Outcome::Deferred {
                missing: vec![format!("{} from {}", gap.capability, gap.owner)],
            };
        }
        let missing: Vec<String> = treatment
            .evidence
            .iter()
            .filter(|kind| !has_evidence(fact, kind))
            .cloned()
            .collect();
        if !missing.is_empty() {
            return Outcome::Deferred { missing };
        }
        let mut amounts: BTreeMap<String, (Money, String)> = BTreeMap::new();
        for quantity in &fact.quantities {
            if let (Some(UnitKind::Currency), Ok(amount)) =
                (schema.quantities.get(&quantity.name), quantity.exact())
            {
                amounts.insert(quantity.name.clone(), (amount, quantity.unit.clone()));
            }
        }
        let mut calculation_refs = Vec::new();
        if let Some(capability) = &treatment.calculation {
            let Some(calculation) = self.calculations.get(capability) else {
                return Outcome::Indeterminate {
                    reason: format!("The {capability} calculation is not available."),
                };
            };
            let currency = fact
                .quantities
                .iter()
                .find(|quantity| amounts.contains_key(&quantity.name))
                .map(|quantity| quantity.unit.clone());
            match calculation(fact) {
                Ok(results) => {
                    let Some(currency) = currency else {
                        return Outcome::Indeterminate {
                            reason: "The calculation's results have no currency to be counted in."
                                .into(),
                        };
                    };
                    for (name, amount) in results {
                        amounts.insert(name, (amount, currency.clone()));
                    }
                    calculation_refs.push(capability.clone());
                }
                Err(reason) => return Outcome::Indeterminate { reason },
            }
        }
        for (quantity, ceiling) in &treatment.ceilings {
            match (amounts.get(quantity), amounts.get(ceiling)) {
                (Some((amount, _)), Some((limit, _)))
                    if amount.minus(limit).is_negative() || amount == limit => {}
                (Some(_), Some(_)) => {
                    return Outcome::Rejected {
                        reason: format!("{quantity} is more than {ceiling} allows."),
                    }
                }
                _ => {
                    return Outcome::Deferred {
                        missing: vec![format!("{quantity} and {ceiling}")],
                    }
                }
            }
        }
        let dimensions: Vec<(String, String)> = treatment
            .carries
            .iter()
            .filter_map(|key| {
                fact.extensions
                    .get("dimensions")
                    .and_then(|all| all.get(key))
                    .and_then(|value| value.as_str())
                    .map(|value| (key.clone(), value.to_owned()))
            })
            .collect();
        if dimensions.len() != treatment.carries.len() {
            return Outcome::Deferred {
                missing: treatment
                    .carries
                    .iter()
                    .filter(|key| !dimensions.iter().any(|(held, _)| held == *key))
                    .cloned()
                    .collect(),
            };
        }
        let mut effects = Vec::new();
        let mut missing = Vec::new();
        for rule in &treatment.postings {
            match amounts.get(&rule.quantity) {
                Some((amount, currency)) => effects.push(Effect {
                    debit: rule.debit.clone(),
                    credit: rule.credit.clone(),
                    amount: amount.clone(),
                    currency: currency.clone(),
                    dimensions: dimensions.clone(),
                }),
                None if fact.quantity(&rule.quantity).is_some() => {
                    return Outcome::Rejected {
                        reason: format!(
                            "{} is not an amount of money and cannot be posted.",
                            rule.quantity
                        ),
                    };
                }
                None => missing.push(rule.quantity.clone()),
            }
        }
        if !missing.is_empty() {
            return Outcome::Deferred { missing };
        }
        if let Some(total) = &treatment.reconciles_to {
            let Some((expected, _)) = amounts.get(total) else {
                return Outcome::Deferred {
                    missing: vec![total.clone()],
                };
            };
            let sum = effects
                .iter()
                .fold(Money::zero(), |sum, effect| sum.plus(&effect.amount));
            if &sum != expected {
                return Outcome::Rejected {
                    reason: format!(
                        "The parts come to {}, not the {total} of {}.",
                        sum.to_every_place(),
                        expected.to_every_place()
                    ),
                };
            }
        }
        calculation_refs.extend(
            fact.evidence
                .iter()
                .filter(|held| held.starts_with("calculation:"))
                .cloned(),
        );
        Outcome::Decided(Decision {
            fact: (fact.id.clone(), fact.edition),
            treatment: (treatment.id.clone(), treatment.version),
            policy_edition: self.policy_edition.clone(),
            rationale: format!(
                "{} v{} applies to this {} on its evidence {}.",
                treatment.id,
                treatment.version,
                fact.kind.name(),
                fact.evidence.join(", ")
            ),
            effects,
            disclosures: treatment.disclosures.clone(),
            calculation_refs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::fact_contract::FactSchema;
    use super::super::gaps::Gap;
    use super::super::treatments::treatment;
    use super::*;
    use crate::facts::business_fact::sample;
    use crate::facts::types::FactKind;

    fn engine() -> Engine {
        let mut schemas = SchemaRegistry::default();
        schemas.register(FactSchema {
            semantic: "sale".into(),
            version: 1,
            quantities: BTreeMap::from([("consideration".into(), UnitKind::Currency)]),
        });
        let mut treatments = Registry::default();
        treatments.authorise_package("pkg");
        treatments.register(treatment("revenue", "sale")).unwrap();
        Engine::new(schemas, treatments, "policy-1")
    }

    fn caller() -> Caller {
        Caller {
            id: "anyone".into(),
            scopes: vec!["book-b".into()],
        }
    }

    #[test]
    fn a_fact_becomes_a_decision_with_its_effects() {
        let Outcome::Decided(decision) =
            engine().process(&caller(), &sample(FactKind::Sale), "op-1", None)
        else {
            panic!()
        };
        assert_eq!(decision.effects[0].amount, Money::parse("25.00").unwrap());
        assert_eq!(decision.treatment, ("revenue".into(), 1));
        assert_eq!(decision.policy_edition, "policy-1");
    }

    #[test]
    fn authorisation_is_checked_before_anything_else() {
        let outsider = Caller {
            id: "x".into(),
            scopes: vec!["book-c".into()],
        };
        assert!(matches!(
            engine().process(&outsider, &sample(FactKind::Sale), "op-1", None),
            Outcome::Rejected { .. }
        ));
        let lookalike = Caller {
            id: "x".into(),
            scopes: vec!["book".into()],
        };
        assert!(matches!(
            engine().process(&lookalike, &sample(FactKind::Sale), "op-1", None),
            Outcome::Rejected { .. }
        ));
    }

    #[test]
    fn the_same_operation_gives_the_same_answer_once() {
        let mut engine = engine();
        let first = engine.process(&caller(), &sample(FactKind::Sale), "op-1", None);
        assert_eq!(
            engine.process(&caller(), &sample(FactKind::Sale), "op-1", None),
            first
        );
        let mut other = sample(FactKind::Sale);
        other.id = "fact-2".into();
        assert!(matches!(
            engine.process(&caller(), &other, "op-1", None),
            Outcome::Rejected { .. }
        ));
    }

    #[test]
    fn a_missing_amount_or_dependency_defers() {
        let mut engine = engine();
        let mut fact = sample(FactKind::Sale);
        fact.quantities.clear();
        assert_eq!(
            engine.process(&caller(), &fact, "op-1", None),
            Outcome::Deferred {
                missing: vec!["consideration".into()]
            }
        );
        engine
            .gaps
            .record(Gap {
                capability: "c".into(),
                owner: "o".into(),
                expected_contract: "x".into(),
                affected_treatments: vec!["revenue".into()],
                acceptance_evidence: "e".into(),
            })
            .unwrap();
        assert!(matches!(
            engine.process(&caller(), &sample(FactKind::Sale), "op-2", None),
            Outcome::Deferred { .. }
        ));
    }

    #[test]
    fn an_unavailable_calculation_is_indeterminate() {
        let mut schemas = SchemaRegistry::default();
        schemas.register(FactSchema {
            semantic: "sale".into(),
            version: 1,
            quantities: BTreeMap::from([("consideration".into(), UnitKind::Currency)]),
        });
        let mut treatments = Registry::default();
        treatments.authorise_package("pkg");
        let mut calculated = treatment("revenue", "sale");
        calculated.calculation = Some("allocation".into());
        treatments.register(calculated).unwrap();
        let mut engine = Engine::new(schemas, treatments, "p");
        assert!(matches!(
            engine.process(&caller(), &sample(FactKind::Sale), "op", None),
            Outcome::Indeterminate { .. }
        ));
        engine.provide_calculation("allocation", Box::new(|_| Ok(vec![])));
        assert!(matches!(
            engine.process(&caller(), &sample(FactKind::Sale), "op", None),
            Outcome::Decided(_)
        ));
    }
}
