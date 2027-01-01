//! The reference's contents by revision: what each revision lists is kept, so a read of an earlier revision answers what it said then.

use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct Catalogue {
    revisions: BTreeMap<u32, Vec<String>>,
}

impl Catalogue {
    /// The catalogue as this build ships it.
    pub fn shipped() -> Self {
        let mut catalogue = Self::default();
        catalogue.publish(
            1,
            crate::principles::account_types::all()
                .iter()
                .map(|one| one.token.to_owned())
                .collect(),
        );
        catalogue
    }

    pub fn publish(&mut self, revision: u32, entries: Vec<String>) {
        self.revisions.insert(revision, entries);
    }

    /// What the catalogue listed at a revision: the revision itself, or the latest before it.
    pub fn at(&self, revision: u32) -> Option<&[String]> {
        self.revisions
            .range(..=revision)
            .next_back()
            .map(|(_, entries)| entries.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_at_revision_one_answers_what_one_listed() {
        let mut catalogue = Catalogue::default();
        catalogue.publish(1, vec!["a".into(), "b".into()]);
        catalogue.publish(2, vec!["a".into(), "b".into(), "c".into()]);
        assert_eq!(catalogue.at(1).unwrap().len(), 2);
        assert_eq!(catalogue.at(2).unwrap().len(), 3);
        assert!(catalogue.at(0).is_none());
        assert_eq!(Catalogue::shipped().at(1).unwrap().len(), 16);
    }
}
