//! Packages in packages.

use std::collections::BTreeMap;

use vimbai_common::numeric::fractions::Rational;
use vimbai_common::validation::WorkBudget;

use super::{Contents, Package, PackageRef};
use crate::quantities::Quantity;
use crate::UnitError;

/// The packages of one product, every edition.
///
/// A package can only hold one that is already in the list, so none can hold itself, directly or by way of another.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PackageList(BTreeMap<PackageRef, Package>);

impl PackageList {
    pub fn add(&mut self, package: Package) -> Result<(), UnitError> {
        if self.0.contains_key(&package.id) {
            return Err(UnitError::Collision(package.id.to_string()));
        }
        if let Contents::Packages(_, inner) = &package.contents {
            self.get(inner)?;
        }
        self.0.insert(package.id.clone(), package);
        Ok(())
    }

    pub fn get(&self, id: &PackageRef) -> Result<&Package, UnitError> {
        self.0
            .get(id)
            .ok_or_else(|| UnitError::InvalidPackage(id.to_string()))
    }

    /// The edition that is packed now.
    pub fn latest(&self, name: &str) -> Option<&Package> {
        self.0.values().rfind(|one| one.id.name == name)
    }

    pub fn all(&self) -> impl Iterator<Item = &Package> {
        self.0.values()
    }

    /// What `count` packages hold. The count may be a part of one, such as half a carton.
    pub fn inside(
        &self,
        count: &Rational,
        id: &PackageRef,
        budget: &mut WorkBudget,
    ) -> Result<Quantity, UnitError> {
        let mut count = count.clone();
        let mut package = self.get(id)?;
        loop {
            match &package.contents {
                Contents::Exactly(quantity) => return quantity.scaled(&count, budget),
                Contents::Varies => {
                    return Err(UnitError::ContentsNotMeasured(package.id.to_string()))
                }
                Contents::Packages(inner, id) => {
                    count = count.times(&Rational::from_integer((*inner).into()), budget)?;
                    package = self.get(id)?;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, of};

    fn id(name: &str, edition: u32) -> PackageRef {
        PackageRef {
            name: name.into(),
            edition,
        }
    }

    fn list(all: Vec<(&str, u32, Contents)>) -> PackageList {
        let mut list = PackageList::default();
        for (name, edition, contents) in all {
            let package = Package::new(name, edition, contents).expect("a package");
            list.add(package).expect("added");
        }
        list
    }

    fn inside(list: &PackageList, count: i64, id: &PackageRef) -> Result<Quantity, UnitError> {
        list.inside(&Rational::from_integer(count.into()), id, &mut budget())
    }

    #[test]
    fn a_new_edition_does_not_change_the_old_one() {
        let cartons = list(vec![
            ("carton", 1, Contents::Exactly(of("12", "item"))),
            ("carton", 2, Contents::Exactly(of("10", "item"))),
        ]);
        assert_eq!(inside(&cartons, 3, &id("carton", 1)), Ok(of("36", "item")));
        assert_eq!(inside(&cartons, 3, &id("carton", 2)), Ok(of("30", "item")));
        assert_eq!(cartons.latest("carton").map(|one| one.id.edition), Some(2));
        assert!(inside(&cartons, 3, &id("carton", 3)).is_err());
    }

    #[test]
    fn packages_in_packages_are_opened_to_the_last() {
        let all = list(vec![
            ("bottle", 1, Contents::Exactly(of("0.75", "L"))),
            ("carton", 1, Contents::Packages(12, id("bottle", 1))),
            ("pallet", 1, Contents::Packages(40, id("carton", 1))),
        ]);
        assert_eq!(inside(&all, 2, &id("pallet", 1)), Ok(of("720", "L")));
        let half = Rational::new(1.into(), 2.into(), &mut budget()).expect("a half");
        let half = all.inside(&half, &id("carton", 1), &mut budget());
        assert_eq!(half, Ok(of("4.5", "L")));
    }

    #[test]
    fn a_package_cannot_hold_itself_or_one_that_is_not_there() {
        let mut all = PackageList::default();
        let own = Package::new("box", 1, Contents::Packages(2, id("box", 1)));
        assert!(all.add(own.expect("a package")).is_err());
        assert!(all.all().next().is_none());
        assert!(Package::new("box", 1, Contents::Packages(0, id("bag", 1))).is_err());
        assert!(Package::new("box", 0, Contents::Varies).is_err());
        assert!(Package::new("box", 1, Contents::Exactly(of("0", "item"))).is_err());
        let bag = Package::new("bag", 1, Contents::Varies).expect("a package");
        assert!(all.add(bag.clone()).is_ok());
        assert!(matches!(all.add(bag), Err(UnitError::Collision(_))));
    }

    #[test]
    fn a_bag_that_varies_has_to_be_weighed() {
        let bags = list(vec![("bag", 1, Contents::Varies)]);
        assert!(matches!(
            inside(&bags, 3, &id("bag", 1)),
            Err(UnitError::ContentsNotMeasured(_))
        ));
    }
}
