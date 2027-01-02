//! A check that is told to stop stops between records, keeps what it already found, and says it was cancelled, not that it finished
//! or that the input was wrong.

use vimbai_common::validation::Cancellation;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Run<T> {
    Finished(Vec<T>),
    Cancelled { found: Vec<T>, remaining: usize },
}

/// Runs `each` over `items`, checking `cancellation` before each one.
pub fn run_until_cancelled<I, T>(
    items: &[I],
    cancellation: &Cancellation,
    mut each: impl FnMut(&I) -> T,
) -> Run<T> {
    let mut found = Vec::with_capacity(items.len());
    for (at, item) in items.iter().enumerate() {
        if cancellation.is_cancelled() {
            return Run::Cancelled {
                found,
                remaining: items.len() - at,
            };
        }
        found.push(each(item));
    }
    Run::Finished(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopped_after_the_first_of_three_it_keeps_the_first_and_leaves_two_unread() {
        let cancellation = Cancellation::default();
        let items = [1, 2, 3];
        let run = run_until_cancelled(&items, &cancellation, |one| {
            cancellation.cancel();
            one * 10
        });
        assert_eq!(
            run,
            Run::Cancelled {
                found: vec![10],
                remaining: 2
            }
        );
        let fresh = Cancellation::default();
        assert_eq!(
            run_until_cancelled(&items, &fresh, |one| *one),
            Run::Finished(vec![1, 2, 3])
        );
    }
}
