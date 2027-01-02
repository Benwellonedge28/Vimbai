//! The distributed accounting contract (DISTRIBUTED-ACCOUNTING-CONTRACT and DISTRIBUTED-ACCOUNTING-DESIGN): every
//! message between places carries its scope, the fact's identity and edition, the policy edition, its evidence and, once
//! there is one, the commitment receipt. Any authorised consumer can send one without being named in accounting code,
//! and the same pinned fact and policy give the same decision on every node.

use crate::facts::business_fact::BusinessFact;
use crate::universal::engine::{Caller, Engine, Outcome};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Envelope {
    pub scope: String,
    pub fact: BusinessFact,
    pub policy_edition: String,
    pub receipt: Option<String>,
}

impl Envelope {
    pub fn check(&self) -> Result<(), String> {
        if self.scope != self.fact.scope {
            return Err("The envelope's scope and its fact's scope differ.".into());
        }
        if self.policy_edition.trim().is_empty() {
            return Err("The envelope names no policy edition.".into());
        }
        Ok(())
    }
}

/// Decide an envelope on one node. A node on another policy edition refuses rather than deciding differently.
pub fn decide_on_node(engine: &Engine, caller: &Caller, envelope: &Envelope) -> Outcome {
    if let Err(reason) = envelope.check() {
        return Outcome::Rejected { reason };
    }
    if envelope.policy_edition != engine.policy_edition {
        return Outcome::Rejected {
            reason: format!(
                "This node applies policy {}, not {}.",
                engine.policy_edition, envelope.policy_edition
            ),
        };
    }
    engine.decide(caller, &envelope.fact, None)
}
