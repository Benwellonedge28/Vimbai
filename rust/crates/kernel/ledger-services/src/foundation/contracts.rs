//! The boundary between a service and the ports it reads through: a port answers with what it observed and how completely, and the
//! service carries both across unchanged. A port that says its answer is incomplete is never read as a complete one.

use crate::foundation::completeness::Completeness;

/// What a source port gives back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortObservation<T> {
    pub value: T,
    pub completeness: Completeness,
    /// The port's own reference to what it read, such as a snapshot id.
    pub reference: String,
}

/// A source a service reads through. The store is one; a test double is another.
pub trait SourcePort<T> {
    fn observe(&self) -> Result<PortObservation<T>, crate::foundation::ServiceError>;
}

/// The observation in the service's own terms, with nothing added and nothing upgraded.
pub fn carried<T, U>(
    observation: PortObservation<T>,
    translate: impl FnOnce(T) -> U,
) -> PortObservation<U> {
    PortObservation {
        value: translate(observation.value),
        completeness: observation.completeness,
        reference: observation.reference,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Halfway;

    impl SourcePort<u32> for Halfway {
        fn observe(&self) -> Result<PortObservation<u32>, crate::foundation::ServiceError> {
            Ok(PortObservation {
                value: 5,
                completeness: Completeness::Partial,
                reference: "R".into(),
            })
        }
    }

    #[test]
    fn an_incomplete_observation_stays_incomplete_with_its_reference() {
        let seen = carried(Halfway.observe().unwrap(), |value| value.to_string());
        assert_eq!(seen.completeness, Completeness::Partial);
        assert_eq!(seen.reference, "R");
        assert_eq!(seen.value, "5");
    }
}
