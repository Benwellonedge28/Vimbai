//! The ports: typed boundaries that any consumer can use. The owning crates carry out the effects; Accounting only asks and
//! reads. When an owner accepts a request but cannot yet show a durable outcome, the answer is pending, not committed.

pub mod authorisation;
pub mod clock;
pub mod currency;
pub mod domain_events;
pub mod evidence;
pub mod ledger;
pub mod persistence;
pub mod resource_budget;

/// What a port call came back with. Reaching the owner is not the same as the owner committing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply<T> {
    Done(T),
    Pending,
    Unavailable { reference: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unavailable_keeps_its_reference() {
        let reply: Reply<()> = Reply::Unavailable {
            reference: "R".into(),
        };
        assert_eq!(
            reply,
            Reply::Unavailable {
                reference: "R".into()
            }
        );
    }
}
