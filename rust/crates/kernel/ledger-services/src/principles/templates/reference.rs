//! A template named by its stable id and the edition it is taken from, bound before it is rendered.

use crate::principles::templates::version::{supported, EDITION};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateRef {
    pub id: String,
    pub edition: u32,
}

impl TemplateRef {
    pub fn current(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            edition: EDITION,
        }
    }

    pub fn bind(id: &str, edition: u32) -> Result<Self, String> {
        if !supported(edition) {
            return Err(format!(
                "template edition {edition} is not one this build issued"
            ));
        }
        if !crate::principles::templates::catalogue::ids().contains(&id) {
            return Err(format!("there is no template called {id}"));
        }
        Ok(Self {
            id: id.to_owned(),
            edition,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_binds_only_to_an_issued_edition() {
        assert!(TemplateRef::bind("sale", 1).is_ok());
        assert!(TemplateRef::bind("sale", 7).is_err());
        assert!(TemplateRef::bind("teleport", 1).is_err());
    }
}
