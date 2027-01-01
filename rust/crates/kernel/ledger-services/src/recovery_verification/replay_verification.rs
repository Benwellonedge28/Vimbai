//! An operation replayed into the copy keeps its original id; one whose outcome is not known is not posted again under a new id.

pub fn may_replay(original_id: &str, outcome_known: bool) -> Result<String, &'static str> {
    if outcome_known {
        Ok(original_id.to_owned())
    } else {
        Err("its outcome is not known, so it is not posted again")
    }
}
