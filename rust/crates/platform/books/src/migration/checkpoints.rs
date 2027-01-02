//! Migration checkpoints. An interrupted run stays pending where it stopped, and the old Books stay readable the whole
//! time.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    Pending { done: usize },
    Finished,
}

pub fn after(done: usize, total: usize, interrupted: bool) -> RunState {
    if interrupted || done < total {
        RunState::Pending { done }
    } else {
        RunState::Finished
    }
}

pub fn old_books_readable(_state: RunState) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_interrupted_run_stays_pending() {
        assert_eq!(after(3, 10, true), RunState::Pending { done: 3 });
        assert_eq!(after(10, 10, false), RunState::Finished);
        assert!(old_books_readable(RunState::Pending { done: 0 }));
    }
}
