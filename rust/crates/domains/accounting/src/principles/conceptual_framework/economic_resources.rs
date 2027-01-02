//! Economic resources: a resource qualifies from evidence of rights or control. An ownership label, an invoice and a
//! payment are each different inputs, and none of them alone is control.

#[derive(Default)]
pub struct ResourceEvidence {
    pub ownership_label: bool,
    pub invoice: bool,
    pub payment: bool,
    pub control: bool,
}

pub fn qualifies(evidence: &ResourceEvidence) -> bool {
    evidence.control
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_invoices_and_payments_are_not_control() {
        assert!(!qualifies(&ResourceEvidence {
            ownership_label: true,
            invoice: true,
            payment: true,
            control: false
        }));
        assert!(qualifies(&ResourceEvidence {
            control: true,
            ..ResourceEvidence::default()
        }));
    }
}
