//! A cash review session is checkpointed at a stable cut, and keeps its open exceptions and the original operation.

pub struct Checkpoint {
    pub cut: String,
    pub open_exceptions: Vec<String>,
    pub operation: String,
}

pub fn resume<'a>(checkpoint: &'a Checkpoint, current_cut: &str) -> Result<&'a Checkpoint, String> {
    if checkpoint.cut != current_cut {
        return Err(format!(
            "The session was checkpointed at {}, not {current_cut}.",
            checkpoint.cut
        ));
    }
    Ok(checkpoint)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_resumes_at_its_own_cut() {
        let checkpoint = Checkpoint {
            cut: "2027-01-31".into(),
            open_exceptions: vec!["s2".into()],
            operation: "op-1".into(),
        };
        assert_eq!(
            resume(&checkpoint, "2027-01-31")
                .unwrap()
                .open_exceptions
                .len(),
            1
        );
        assert!(resume(&checkpoint, "2027-02-28").is_err());
    }
}
