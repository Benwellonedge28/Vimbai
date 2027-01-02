//! The schedule policy at a revision. A new revision decides future requests; jobs already made keep their own
//! revision and outcome.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    pub id: String,
    pub policy_revision: u32,
}

pub fn after_policy_change(jobs: &[Job], _new_revision: u32) -> Vec<Job> {
    jobs.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_policy_edit_does_not_rewrite_old_jobs() {
        let jobs = [Job {
            id: "j1".into(),
            policy_revision: 1,
        }];
        assert_eq!(after_policy_change(&jobs, 2)[0].policy_revision, 1);
    }
}
