//! Apply Book and inherited organisation restrictions within one signed snapshot.

pub(crate) mod book;
pub(crate) mod conflicts;
pub(crate) mod organisation;
pub(crate) mod resource;
pub(crate) mod restrictions;

/// The signed source of an applicable rule within a Book authority snapshot.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RuleLayer {
    #[default]
    Book,
    OrganisationRestriction,
}
