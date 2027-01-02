//! Submission: a validated candidate goes to Ledger Services with its original operation id. When the answer is lost the
//! work stays pending until the receipt is found; it is never sent again under a new id.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Accepted { receipt: String },
    Refused { reason: String },
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Submitted {
    Posted(String),
    Refused(String),
    AwaitingReceipt { operation: String },
}

pub fn submit(operation: &str, send: impl FnOnce(&str) -> Answer) -> Submitted {
    match send(operation) {
        Answer::Accepted { receipt } => Submitted::Posted(receipt),
        Answer::Refused { reason } => Submitted::Refused(reason),
        Answer::Unknown => Submitted::AwaitingReceipt {
            operation: operation.to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_answer_keeps_the_operation_id() {
        let outcome = submit("op-7", |_| Answer::Unknown);
        assert_eq!(
            outcome,
            Submitted::AwaitingReceipt {
                operation: "op-7".into()
            }
        );
        assert_eq!(
            submit("op-7", |id| Answer::Accepted {
                receipt: format!("r-{id}")
            }),
            Submitted::Posted("r-op-7".into())
        );
    }
}
