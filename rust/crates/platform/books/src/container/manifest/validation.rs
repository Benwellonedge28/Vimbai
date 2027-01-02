//! Checking a manifest before anything is extracted: it names a Book, segments are distinct, every component has a
//! segment, required features are known and every dependency is carried.

use std::collections::BTreeSet;

use super::dependency_manifest;
use super::segment_manifest;
use super::Manifest;
use crate::container::format::features;
use crate::errors::BookError;

pub fn check(manifest: &Manifest) -> Result<(), BookError> {
    features::check(&manifest.features.iter().cloned().collect::<BTreeSet<_>>())?;
    segment_manifest::distinct(&manifest.segments)?;
    let with_segments: BTreeSet<&str> = manifest
        .segments
        .iter()
        .map(|segment| segment.component.as_str())
        .collect();
    if let Some(bare) = manifest
        .components
        .iter()
        .find(|component| !with_segments.contains(component.id.as_str()))
    {
        return Err(BookError::IncompleteEvidence(format!(
            "Component {} has no segment in this container.",
            bare.id
        )));
    }
    let carried: Vec<&str> = manifest
        .components
        .iter()
        .map(|component| component.id.as_str())
        .collect();
    if let Some(unmet) = dependency_manifest::unmet(&manifest.dependencies, &carried).first() {
        return Err(BookError::IncompleteEvidence(format!(
            "{} needs {}, which this container does not carry.",
            unmet.component, unmet.needs
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::manifest::component_manifest::ComponentEntry;
    use crate::container::manifest::dependency_manifest::Dependency;
    use crate::container::manifest::sample;

    #[test]
    fn a_component_without_data_or_a_missing_need_is_refused() {
        assert!(check(&sample()).is_ok());
        let mut bare = sample();
        bare.components.push(ComponentEntry {
            id: "payroll".into(),
            schema_version: 1,
        });
        assert!(check(&bare).is_err());
        let mut unmet = sample();
        unmet.dependencies.push(Dependency {
            component: "ledger".into(),
            needs: "tax".into(),
        });
        assert!(check(&unmet).is_err());
    }
}
