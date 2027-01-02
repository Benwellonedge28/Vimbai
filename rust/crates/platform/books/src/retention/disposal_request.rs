//! A request to dispose of records keeps its own id and the scope it asked for, whatever becomes of it. Approval and
//! the deletion itself are separate records.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisposalRequest {
    pub id: String,
    pub scope: Vec<String>,
    pub approved: Option<bool>,
    pub deleted: bool,
}

pub fn request(id: &str, scope: &[&str]) -> DisposalRequest {
    DisposalRequest {
        id: id.to_owned(),
        scope: scope.iter().map(|one| (*one).to_owned()).collect(),
        approved: None,
        deleted: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_not_an_approval_or_a_deletion() {
        let made = request("d-1", &["r1"]);
        assert_eq!(made.approved, None);
        assert!(!made.deleted);
    }
}
