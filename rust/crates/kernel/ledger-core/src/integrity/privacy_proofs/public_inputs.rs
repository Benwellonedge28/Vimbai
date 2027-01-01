//! What a privacy proof would have to show in the open: the Book, the position and the commitment at that position. A proof whose open
//! part names another position or commitment is not a proof about this statement.

use crate::integrity::digest::Digest;
use crate::integrity::privacy_proofs::statement::Statement;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicInputs {
    pub book: String,
    pub at_position: u64,
    pub commitment: Digest,
}

pub fn public_inputs(statement: &Statement, commitment_there: Digest) -> PublicInputs {
    PublicInputs {
        book: statement.scope.book.to_string(),
        at_position: statement.at_position,
        commitment: commitment_there,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;
    use crate::integrity::privacy_proofs::statement::Claim;
    use crate::tests::scope;

    #[test]
    fn the_open_part_names_the_statements_book_and_position() {
        let said = Statement {
            scope: scope("b"),
            at_position: 40,
            claim: Claim::EntryIncluded { entry: "e1".into() },
        };
        let digest = Digest {
            purpose_code: Purpose::Journal.code(),
            bytes: [3; 32],
        };
        let open = public_inputs(&said, digest);
        assert_eq!((open.book.as_str(), open.at_position), ("b", 40));
        assert_ne!(
            open,
            public_inputs(
                &Statement {
                    at_position: 41,
                    ..said
                },
                digest
            )
        );
    }
}
