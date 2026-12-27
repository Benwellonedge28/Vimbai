//! One package of one product.

use std::fmt;

use crate::quantities::Quantity;
use crate::UnitError;

/// A name and an edition. When a carton of 12 becomes a carton of 10, it gets a new edition, and cartons sold before stay cartons of 12.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PackageRef {
    pub name: String,
    pub edition: u32,
}

impl fmt::Display for PackageRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.name, self.edition)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Contents {
    /// Always the same.
    Exactly(Quantity),
    /// A number of smaller packages, such as 40 cartons on a pallet.
    Packages(u64, PackageRef),
    /// Different each time, so each one has to be measured.
    Varies,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    pub(super) id: PackageRef,
    pub(super) contents: Contents,
}

impl Package {
    pub fn new(name: &str, edition: u32, contents: Contents) -> Result<Self, UnitError> {
        let name = name.trim();
        let empty = match &contents {
            Contents::Exactly(quantity) => quantity.is_zero() || quantity.is_negative(),
            Contents::Packages(count, _) => *count == 0,
            Contents::Varies => false,
        };
        if name.is_empty() || edition == 0 || empty {
            return Err(UnitError::InvalidPackage(format!("{name:?}")));
        }
        Ok(Self {
            id: PackageRef {
                name: name.to_owned(),
                edition,
            },
            contents,
        })
    }

    pub fn id(&self) -> &PackageRef {
        &self.id
    }

    pub fn contents(&self) -> &Contents {
        &self.contents
    }
}
