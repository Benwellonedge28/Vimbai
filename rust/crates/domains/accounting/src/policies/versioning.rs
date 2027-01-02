//! Policy versioning: an edition never changes once published; a new edition names the one it follows, so history can be
//! read back.

use std::collections::BTreeMap;

#[derive(Default)]
pub struct Editions {
    published: BTreeMap<u32, (String, Option<u32>)>,
}

impl Editions {
    pub fn publish(
        &mut self,
        edition: u32,
        content: &str,
        follows: Option<u32>,
    ) -> Result<(), String> {
        if self.published.contains_key(&edition) {
            return Err(format!(
                "Edition {edition} is already published and cannot change."
            ));
        }
        if let Some(previous) = follows {
            if !self.published.contains_key(&previous) {
                return Err(format!("Edition {previous} does not exist."));
            }
        }
        self.published
            .insert(edition, (content.to_owned(), follows));
        Ok(())
    }

    pub fn lineage(&self, edition: u32) -> Vec<u32> {
        let mut out = vec![edition];
        let mut current = edition;
        while let Some((_, Some(previous))) = self.published.get(&current) {
            out.push(*previous);
            current = *previous;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editions_are_immutable_and_traceable() {
        let mut editions = Editions::default();
        editions.publish(1, "a", None).unwrap();
        editions.publish(2, "b", Some(1)).unwrap();
        assert!(editions.publish(2, "c", Some(1)).is_err());
        assert_eq!(editions.lineage(2), vec![2, 1]);
    }
}
