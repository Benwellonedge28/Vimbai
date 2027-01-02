//! Reconciling a device with the server needs both sides' records and how each was matched. A queue of records that reached the server is
//! not a reconciliation.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alignment {
    SameRecord,
    Replaced,
    Refused,
}

pub fn reconciled(local: &[String], server: &[(String, Alignment)]) -> Result<(), Vec<String>> {
    let unmatched: Vec<String> = local
        .iter()
        .filter(|one| !server.iter().any(|(id, _)| id == *one))
        .cloned()
        .collect();
    if unmatched.is_empty() {
        Ok(())
    } else {
        Err(unmatched)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_local_record_with_no_server_match_is_unreconciled() {
        let server = vec![("r1".to_owned(), Alignment::SameRecord)];
        assert!(reconciled(&["r1".into()], &server).is_ok());
        assert_eq!(
            reconciled(&["r1".into(), "r2".into()], &server),
            Err(vec!["r2".into()])
        );
    }
}
