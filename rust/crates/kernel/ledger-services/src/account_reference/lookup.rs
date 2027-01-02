//! Reading an account by number from the Book's own store. Absent, unavailable and closed-but-kept are three answers.

use vimbai_store::{Graph, Records, LEDGER_ACCOUNT};

use crate::account_reference::descriptor::AccountDescriptor;
use crate::account_reference::status::AccountStatus;
use crate::foundation::{ServiceError, ServiceScope};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Looked {
    Found(AccountDescriptor),
    /// Closed, and kept for the years it was used.
    Retained(AccountDescriptor),
    Absent,
}

pub fn look_up<G: Graph + ?Sized>(
    graph: &G,
    scope: &ServiceScope,
    number: &str,
) -> Result<Looked, ServiceError> {
    let chart = Records::new(graph, LEDGER_ACCOUNT).every(&scope.store())?;
    let Some(account) = chart
        .iter()
        .find(|row| row.get("account_number").and_then(|n| n.as_str()) == Some(number))
    else {
        return Ok(Looked::Absent);
    };
    let found = AccountDescriptor::of(account);
    Ok(match found.status {
        AccountStatus::Closed { .. } | AccountStatus::Inactive => Looked::Retained(found),
        _ => Looked::Found(found),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use vimbai_store::fake::MemoryGraph;

    #[test]
    fn absent_and_closed_but_kept_are_different_answers() {
        let graph = MemoryGraph::new();
        let scope = ServiceScope::book("u", "b").unwrap();
        Records::new(&graph, LEDGER_ACCOUNT)
            .create(
                &scope.store(),
                &json!({"account_number": "6100", "name": "Rent", "closed_on": "2026-06-30"}),
            )
            .unwrap();
        assert!(matches!(
            look_up(&graph, &scope, "6100").unwrap(),
            Looked::Retained(_)
        ));
        assert_eq!(look_up(&graph, &scope, "9999").unwrap(), Looked::Absent);
    }
}
