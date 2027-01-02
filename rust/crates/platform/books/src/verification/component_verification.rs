//! Checking components: every component the manifest lists has data, and every dependency is carried.

use super::Check;
use crate::container::manifest::validation;
use crate::container::manifest::Manifest;

pub fn check(manifest: &Manifest) -> Check {
    Check::from(
        "components",
        validation::check(manifest).map_err(|error| error.message().to_owned()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::manifest::component_manifest::ComponentEntry;
    use crate::container::manifest::sample;

    #[test]
    fn a_component_without_data_fails() {
        assert!(check(&sample()).passed);
        let mut bare = sample();
        bare.components.push(ComponentEntry {
            id: "payroll".into(),
            schema_version: 1,
        });
        assert!(!check(&bare).passed);
    }
}
