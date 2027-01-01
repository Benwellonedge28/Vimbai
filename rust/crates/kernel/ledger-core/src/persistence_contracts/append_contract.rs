//! What a store must do to append: write entries in order, keep the exact bytes, and let the result be read back. An append is trusted
//! only once the entry read back gives the commitment that was written.

use crate::integrity::digest::Digest;

#[derive(Debug, PartialEq, Eq)]
pub enum Appended {
    Confirmed,
    ReadBackDiffers,
    NotReadBack,
}

pub fn confirm_append(written: &Digest, read_back: Option<&Digest>) -> Appended {
    match read_back {
        None => Appended::NotReadBack,
        Some(one) if one == written => Appended::Confirmed,
        Some(_) => Appended::ReadBackDiffers,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;

    #[test]
    fn an_append_is_confirmed_only_by_reading_the_same_commitment_back() {
        let digest = |byte| Digest {
            purpose_code: Purpose::Journal.code(),
            bytes: [byte; 32],
        };
        assert_eq!(
            confirm_append(&digest(1), Some(&digest(1))),
            Appended::Confirmed
        );
        assert_eq!(
            confirm_append(&digest(1), Some(&digest(2))),
            Appended::ReadBackDiffers
        );
        assert_eq!(confirm_append(&digest(1), None), Appended::NotReadBack);
    }
}
