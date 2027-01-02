//! Chart templates: candidate account purposes for a kind of Book, each template with an explicit version. Reading a
//! template writes nothing into a chart; instantiating one is a separate, explicit step, and a template never grants
//! posting rights or sets a tax rate.

pub mod commercial;
pub mod household;
pub mod nonprofit;
pub mod personal;
pub mod public_sector;
pub mod registry;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Template {
    pub id: &'static str,
    pub version: u32,
    pub purposes: &'static [(&'static str, &'static str)],
}

/// Check a template: every purpose has a category from the chart's five, and no purpose appears twice.
pub fn validate(template: &Template) -> Result<(), String> {
    for (index, (purpose, category)) in template.purposes.iter().enumerate() {
        if !["asset", "liability", "equity", "income", "expense"].contains(category) {
            return Err(format!("{purpose} has an unknown category {category}."));
        }
        if template.purposes[..index]
            .iter()
            .any(|(earlier, _)| earlier == purpose)
        {
            return Err(format!("{purpose} appears twice."));
        }
    }
    Ok(())
}

/// Instantiate: returns the purposes to add; the caller decides whether and where to write them.
pub fn instantiate(
    template: &Template,
    confirmed: bool,
) -> Result<Vec<(&'static str, &'static str)>, String> {
    if !confirmed {
        return Err("Instantiating a template is an explicit step.".into());
    }
    validate(template)?;
    Ok(template.purposes.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_is_valid_and_reading_writes_nothing() {
        for template in [
            commercial::TEMPLATE,
            household::TEMPLATE,
            nonprofit::TEMPLATE,
            personal::TEMPLATE,
            public_sector::TEMPLATE,
        ] {
            validate(&template).unwrap_or_else(|error| panic!("{}: {error}", template.id));
        }
        assert!(instantiate(&commercial::TEMPLATE, false).is_err());
        assert!(!instantiate(&commercial::TEMPLATE, true).unwrap().is_empty());
    }
}
