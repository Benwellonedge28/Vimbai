//! Evidence of a relation: who proposed it, who approved it, and what it does not do. A new Company relation takes on
//! none of the predecessor's liabilities or members.

use super::relation::Relation;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelationEvidence {
    pub relation: Relation,
    pub proposed_by: String,
    pub approved_by: Option<String>,
    pub transfers_liabilities: bool,
    pub transfers_members: bool,
}

pub fn record(
    relation: Relation,
    proposed_by: &str,
    approved_by: Option<&str>,
) -> RelationEvidence {
    RelationEvidence {
        relation,
        proposed_by: proposed_by.to_owned(),
        approved_by: approved_by.map(str::to_owned),
        transfers_liabilities: false,
        transfers_members: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;
    use crate::relationships::relation::propose;
    use crate::relationships::relation_type::RelationType;

    #[test]
    fn a_successor_company_takes_nothing_by_relation() {
        let relation = propose(
            &BookId::parse("old").unwrap(),
            &BookId::parse("new").unwrap(),
            RelationType::PredecessorSuccessor,
        )
        .unwrap();
        let evidence = record(relation, "rudo", Some("board"));
        assert!(!evidence.transfers_liabilities && !evidence.transfers_members);
    }
}
