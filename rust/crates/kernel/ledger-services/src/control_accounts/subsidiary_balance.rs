//! The members' total under one edition of a relationship. Members the edition does not carry are left out and named; members it
//! carries that were not read make the total partial.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::control_accounts::relationship::Relationship;
use crate::foundation::completeness::{Completeness, CoverageReport};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubsidiaryTotal {
    pub total: Money,
    pub coverage: CoverageReport,
    pub left_out: Vec<String>,
}

pub fn total(relationship: &Relationship, balances: &BTreeMap<String, Money>) -> SubsidiaryTotal {
    let read: Vec<&str> = balances.keys().map(String::as_str).collect();
    let left_out = relationship
        .unmapped(&read)
        .into_iter()
        .map(str::to_owned)
        .collect();
    let carried: Vec<&str> = relationship.members.iter().map(String::as_str).collect();
    let present: Vec<&str> = read
        .iter()
        .copied()
        .filter(|member| carried.contains(member))
        .collect();
    let total = Money::sum(
        &present
            .iter()
            .map(|member| balances[*member].clone())
            .collect::<Vec<_>>(),
    );
    SubsidiaryTotal {
        total,
        coverage: CoverageReport::compare(Some(&carried), &present),
        left_out,
    }
}

impl SubsidiaryTotal {
    pub fn complete(&self) -> bool {
        self.coverage.completeness == Completeness::Complete
    }
}
