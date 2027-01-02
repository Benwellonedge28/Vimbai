//! Scheduler checkpoints: work staged so far, kept for recovery, apart from the last backup that was published and can
//! be used.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SchedulerState {
    pub staged: Option<String>,
    pub last_published: Option<String>,
}

pub fn usable(state: &SchedulerState) -> Option<&str> {
    state.last_published.as_deref()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staged_work_is_not_the_usable_backup() {
        let state = SchedulerState {
            staged: Some("b-new".into()),
            last_published: Some("b-old".into()),
        };
        assert_eq!(usable(&state), Some("b-old"));
    }
}
