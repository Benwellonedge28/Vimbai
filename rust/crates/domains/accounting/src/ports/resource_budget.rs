//! The resource budget: work is bounded and can be cancelled, without changing any accounting treatment. An authoritative
//! result is never quietly cut short; running out of budget says where it stopped.

#[derive(Debug, PartialEq, Eq)]
pub enum Run {
    Complete(usize),
    Stopped {
        processed: usize,
        continue_from: usize,
    },
}

pub fn run(items: usize, budget: usize) -> Run {
    if items <= budget {
        Run::Complete(items)
    } else {
        Run::Stopped {
            processed: budget,
            continue_from: budget,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_run_says_where_it_stopped() {
        assert_eq!(run(10, 20), Run::Complete(10));
        assert_eq!(
            run(30, 20),
            Run::Stopped {
                processed: 20,
                continue_from: 20
            }
        );
    }
}
