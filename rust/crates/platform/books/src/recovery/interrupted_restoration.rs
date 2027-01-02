//! A restoration that stopped part way. It keeps its original operation id and how much it covered; resuming continues that
//! operation rather than starting a new one, and it is not a success until every part is done.

use super::Interrupted;

pub fn found(operation: &str, done: usize, total: usize) -> Interrupted {
    Interrupted {
        operation: operation.to_owned(),
        kind: "restoration",
        done,
        total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_interrupted_restoration_resumes_under_its_own_id() {
        let stopped = found("op-7", 2, 5);
        assert!(!stopped.finished());
        assert_eq!(stopped.resume_from(), 2);
        assert_eq!(stopped.operation, "op-7");
        assert!(found("op-7", 5, 5).finished());
    }
}
