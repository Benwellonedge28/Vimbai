//! Taking a Book out and bringing one in: export and import through the Book container, transfers between devices,
//! storage and people, and interoperability with other formats. A package describes what it carries; it is not proof
//! the export, import or transfer succeeded, and no transfer makes anyone a member.

pub mod export;
pub mod import;
pub mod interoperability;
pub mod package;
pub mod profiles;
pub mod transfer;
