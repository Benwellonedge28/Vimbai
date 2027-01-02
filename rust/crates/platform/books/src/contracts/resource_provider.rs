//! Resources a Book uses (templates, attachments, rule packs), bound to one Book and edition. Only an applied, verified
//! resource is used; one that is planned or was interrupted is reported as such.

use super::{Binding, Outcome, Stage};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resource {
    pub binding: Binding,
    pub name: String,
    pub stage: Stage,
    pub bytes_verified: bool,
}

pub trait ResourceProvider {
    fn resource(&self, binding: &Binding, name: &str) -> Outcome<Resource>;
}

/// What a resource's state means for the Book: usable, or the reason it is not.
pub fn readiness<P: ResourceProvider + ?Sized>(
    provider: &P,
    binding: &Binding,
    name: &str,
) -> Result<Resource, String> {
    match provider.resource(binding, name) {
        Outcome::Qualified(found) if found.binding != *binding => {
            Err(format!("{name} belongs to another edition."))
        }
        Outcome::Qualified(found) if found.stage == Stage::Planned => {
            Err(format!("{name} is planned, not applied."))
        }
        Outcome::Qualified(found) if found.stage == Stage::Interrupted => {
            Err(format!("{name} was interrupted."))
        }
        Outcome::Qualified(found) if !found.bytes_verified => {
            Err(format!("{name} has not been verified."))
        }
        Outcome::Qualified(found) => Ok(found),
        Outcome::Unqualified(why) | Outcome::Unresolved(why) | Outcome::Unavailable(why) => {
            Err(why)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;

    struct Is(Stage);
    impl ResourceProvider for Is {
        fn resource(&self, binding: &Binding, name: &str) -> Outcome<Resource> {
            Outcome::Qualified(Resource {
                binding: binding.clone(),
                name: name.into(),
                stage: self.0,
                bytes_verified: true,
            })
        }
    }

    #[test]
    fn an_interrupted_resource_says_so() {
        let binding = Binding::new(&BookId::parse("b").unwrap(), 1);
        assert!(readiness(&Is(Stage::Applied), &binding, "vat-rules").is_ok());
        assert_eq!(
            readiness(&Is(Stage::Interrupted), &binding, "vat-rules").unwrap_err(),
            "vat-rules was interrupted."
        );
    }
}
