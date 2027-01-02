//! Warranties: an assurance warranty is a cost provision; a warranty sold as an extra service is its own obligation with
//! revenue deferred.

#[derive(Debug, PartialEq, Eq)]
pub enum Warranty {
    Assurance,
    Service,
}

pub fn classify(sold_separately: bool, beyond_specification: bool) -> Warranty {
    if sold_separately || beyond_specification {
        Warranty::Service
    } else {
        Warranty::Assurance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_extended_warranty_is_a_service() {
        assert_eq!(classify(true, false), Warranty::Service);
        assert_eq!(classify(false, false), Warranty::Assurance);
    }
}
