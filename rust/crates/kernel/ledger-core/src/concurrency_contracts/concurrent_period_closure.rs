//! Postings and a close against one period, in the order they committed. A close moves the period to a new edition; a posting that read
//! the earlier edition and commits after the close is refused.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Post { read: u64 },
    Close { read: u64 },
}

/// Which steps are accepted, in commit order, starting from `edition`.
pub fn replay(mut edition: u64, steps: &[Step]) -> Vec<bool> {
    let mut closed = false;
    steps
        .iter()
        .map(|step| match *step {
            Step::Post { read } => read == edition && !closed,
            Step::Close { read } => {
                let accepted = read == edition && !closed;
                if accepted {
                    closed = true;
                    edition += 1;
                }
                accepted
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whichever_commits_first_decides() {
        assert_eq!(
            replay(4, &[Step::Close { read: 4 }, Step::Post { read: 4 }]),
            vec![true, false]
        );
        assert_eq!(
            replay(4, &[Step::Post { read: 4 }, Step::Close { read: 4 }]),
            vec![true, true]
        );
    }
}
