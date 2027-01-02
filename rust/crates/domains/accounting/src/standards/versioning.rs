//! Versioning: a published edition is immutable and addressed by its content. The edition a past decision used is kept,
//! and fetching new content never activates it.

use std::collections::BTreeMap;

#[derive(Default)]
pub struct Versions {
    published: BTreeMap<String, String>,
    active: Option<String>,
}

impl Versions {
    /// Publish content under its hash; the same hash with different content is refused.
    pub fn publish(&mut self, hash: &str, content: &str) -> Result<(), String> {
        match self.published.get(hash) {
            Some(held) if held != content => {
                Err("This hash already names different content.".into())
            }
            Some(_) => Ok(()),
            None => {
                self.published.insert(hash.to_owned(), content.to_owned());
                Ok(())
            }
        }
    }

    pub fn activate(&mut self, hash: &str, authorised: bool) -> Result<(), String> {
        if !authorised {
            return Err("Activation needs authorisation; fetching is not enough.".into());
        }
        if !self.published.contains_key(hash) {
            return Err("Only published content can be activated.".into());
        }
        self.active = Some(hash.to_owned());
        Ok(())
    }

    pub fn active(&self) -> Option<&str> {
        self.active.as_deref()
    }

    pub fn content(&self, hash: &str) -> Option<&str> {
        self.published.get(hash).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fetched_content_is_not_active() {
        let mut versions = Versions::default();
        versions.publish("h1", "rules v1").unwrap();
        versions.activate("h1", true).unwrap();
        versions.publish("h2", "rules v2").unwrap();
        assert_eq!(versions.active(), Some("h1"));
        assert!(versions.activate("h2", false).is_err());
        assert!(versions.publish("h1", "tampered").is_err());
        assert_eq!(versions.content("h1"), Some("rules v1"));
    }
}
