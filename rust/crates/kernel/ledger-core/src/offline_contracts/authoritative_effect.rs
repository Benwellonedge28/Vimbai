//! Work done on a device becomes posted only with the server's receipt for it in its Book. A local "posted" label, or a note that it was
//! delivered, does not make it posted.

#[derive(Debug, PartialEq, Eq)]
pub enum LocalWork {
    Proposed,
    Delivered,
    Posted { receipt: String },
}

pub fn elevate(delivered: bool, receipt_for_this_book: Option<&str>) -> LocalWork {
    match (receipt_for_this_book, delivered) {
        (Some(receipt), _) => LocalWork::Posted {
            receipt: receipt.to_owned(),
        },
        (None, true) => LocalWork::Delivered,
        (None, false) => LocalWork::Proposed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delivered_is_not_posted() {
        assert_eq!(elevate(true, None), LocalWork::Delivered);
        assert_eq!(
            elevate(true, Some("r-1")),
            LocalWork::Posted {
                receipt: "r-1".into()
            }
        );
    }
}
