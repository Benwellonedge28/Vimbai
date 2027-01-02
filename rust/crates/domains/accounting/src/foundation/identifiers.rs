//! Identifiers: the source fact, the recognition decision, the original operation and the durable journal effect each have
//! their own kind of id, and one can never be passed as another. Ids are scoped by their owner, so the same reference from
//! two domains is two facts.

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourceFact {
    pub owner: String,
    pub reference: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operation(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effect(pub String);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_reference_from_two_owners_is_two_facts() {
        let sales = SourceFact {
            owner: "sales".into(),
            reference: "R-10".into(),
        };
        let stock = SourceFact {
            owner: "stock".into(),
            reference: "R-10".into(),
        };
        assert_ne!(sales, stock);
    }
}
