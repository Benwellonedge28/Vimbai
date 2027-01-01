//! A correction names the exact entry it corrects: its Book, its id and the commitment it was stamped with. A correction compared against
//! an entry that was changed, or from another Book, is refused.

use crate::foundation::errors::LedgerError;
use crate::foundation::identifiers::EntryId;
use crate::foundation::scope::LedgerScope;
use crate::integrity::digest::Digest;
use crate::integrity::hash_chains::Committed;
use crate::model::entry::Entry;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OriginalBinding {
    pub scope: LedgerScope,
    pub entry: EntryId,
    pub commitment: Digest,
}

pub fn check_binding<'a>(
    binding: &OriginalBinding,
    held: &'a [(Entry, Committed)],
) -> Result<&'a Entry, LedgerError> {
    let (original, committed) = held
        .iter()
        .find(|(one, _)| one.id == binding.entry)
        .ok_or_else(|| LedgerError::UnknownOriginal {
            entry: binding.entry.to_string(),
        })?;
    binding.scope.require(&original.scope)?;
    if committed.digest != binding.commitment {
        return Err(LedgerError::ChainBroken {
            sequence: committed.sequence,
            why: "the entry corrected is not the one that was stamped".to_owned(),
        });
    }
    Ok(original)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::commit_entry;
    use crate::tests::{budget, entry, line, scope};

    #[test]
    fn a_correction_binds_to_the_stamped_original_and_nothing_else() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let committed = commit_entry(&one, 1, start, &mut budget()).unwrap();
        let held = [(one.clone(), committed.clone())];
        let binding = OriginalBinding {
            scope: scope("b"),
            entry: one.id.clone(),
            commitment: committed.digest,
        };
        assert!(check_binding(&binding, &held).is_ok());
        assert!(check_binding(
            &OriginalBinding {
                commitment: start,
                ..binding.clone()
            },
            &held
        )
        .is_err());
        assert!(check_binding(
            &OriginalBinding {
                scope: scope("c"),
                ..binding
            },
            &held
        )
        .is_err());
    }
}
