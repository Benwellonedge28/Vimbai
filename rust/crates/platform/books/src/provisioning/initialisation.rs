//! Running the plan. Each step runs only if the one before it has a receipt; the first step without one stops the run
//! and is named.

use super::checkpoints::Checkpoint;
use crate::foundation::identity::BookId;

/// Run `steps` with `run`, which answers a receipt or why it could not. Returns the checkpoints made and, if it
/// stopped, the step and reason.
pub fn run<F>(
    book: &BookId,
    steps: &[&str],
    mut run: F,
) -> (Vec<Checkpoint>, Option<(String, String)>)
where
    F: FnMut(&str) -> Result<String, String>,
{
    let mut made = Vec::new();
    for step in steps {
        match run(step) {
            Ok(receipt) => made.push(Checkpoint {
                book: book.clone(),
                step: (*step).to_owned(),
                receipt,
            }),
            Err(why) => return (made, Some(((*step).to_owned(), why))),
        }
    }
    (made, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_failing_step_stops_the_run() {
        let book = BookId::parse("b").unwrap();
        let (made, stopped) = run(&book, &["a", "b", "c"], |step| {
            if step == "b" {
                Err("store down".into())
            } else {
                Ok(format!("r-{step}"))
            }
        });
        assert_eq!(made.len(), 1);
        assert_eq!(stopped, Some(("b".into(), "store down".into())));
    }
}
