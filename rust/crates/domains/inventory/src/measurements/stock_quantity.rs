//! What somebody said about an amount of stock, turned into the unit the stock is kept in.

use serde_json::{json, Value};

use vimbai_common::numeric::fractions::Rational;
use vimbai_common::numeric::precision::Scale;
use vimbai_common::temporal::CivilDate;
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_store::read::{field, refused};
use vimbai_store::StoreError;
use vimbai_units::conversion::Relation;
use vimbai_units::derived::Unit;
use vimbai_units::packaging::{Contents, Package, PackageList, PackageRef};
use vimbai_units::quantities::Quantity;
use vimbai_units::registry::bundled;
use vimbai_units::UnitError;

/// No stock yet, as it is kept in a record: a fraction, because a third of a kilogram has no last digit.
pub(crate) const NOTHING: &str = "0/1";

/// How many decimal places are shown of a figure whose digits do not end.
const PLACES_SHOWN: i64 = 6;

/// Enough for any amount of stock, and the same for every request.
pub(crate) fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: 5_000_000,
        bytes: 50_000_000,
    })
}

pub(crate) fn said(error: UnitError) -> StoreError {
    let mut words = error.to_string();
    if let Some(first) = words.get(..1) {
        words = format!("{}{}", first.to_uppercase(), &words[1..]);
    }
    refused(&format!("{words}."))
}

/// A figure sent as text or as a number, or a word. Nothing when it was not sent.
pub(crate) fn figure_of(payload: &Value, key: &str) -> Option<String> {
    let written = match payload.get(key)? {
        Value::String(text) => text.trim().to_owned(),
        Value::Number(number) => number.to_string(),
        _ => return None,
    };
    (!written.is_empty()).then_some(written)
}

/// A quantity somebody sent under two names.
fn quantity_of(
    payload: &Value,
    figure: &str,
    unit: &str,
    budget: &mut WorkBudget,
) -> Result<Option<Quantity>, StoreError> {
    let (Some(value), Some(named)) = (figure_of(payload, figure), figure_of(payload, unit)) else {
        return Ok(None);
    };
    let unit = bundled().read(&named, budget).map_err(said)?;
    Quantity::parse(&value, unit, budget)
        .map_err(said)
        .map(Some)
}

/// The figure as a fraction, to be kept.
pub(crate) fn kept(quantity: &Quantity) -> String {
    let value = quantity.value();
    format!("{}/{}", value.numerator(), value.denominator())
}

/// Reads [`kept`] again. A record that cannot be read is an error and never nothing.
pub(crate) fn read_kept(
    record: &Value,
    key: &str,
    unit: &Unit,
    budget: &mut WorkBudget,
) -> Result<Quantity, StoreError> {
    let broken = || StoreError::Graph(format!("{key} of a stock record cannot be read"));
    let (above, below) = field(record, key).split_once('/').ok_or_else(broken)?;
    let part = |text: &str| text.parse().map_err(|_| broken());
    let value = Rational::new(part(above)?, part(below)?, budget).map_err(|_| broken())?;
    Ok(Quantity::new(value, unit.clone()))
}

/// The figure in digits. `exact` is false when it had to be rounded to be shown.
pub(crate) fn shown(quantity: &Quantity, budget: &mut WorkBudget) -> Result<Value, StoreError> {
    let places =
        Scale::try_from_i64(PLACES_SHOWN).map_err(|error| StoreError::Graph(error.to_string()))?;
    let written = quantity.written(places, budget).map_err(said)?;
    Ok(json!({
        "quantity": written.figure,
        "unit": quantity.unit().to_string(),
        "exact": written.exact,
    }))
}

/// The unit an item is kept in, its packages, and what is known about it.
pub(crate) struct ItemUnits {
    pub unit: Unit,
    packages: PackageList,
    relation: Option<Relation>,
}

/// An amount in the unit of the stock, and how it was said.
pub(crate) struct Counted {
    pub stock: Quantity,
    pub said_figure: String,
    pub said_unit: String,
    /// `carton@2` when it was counted in packages of this item.
    pub package: Option<String>,
}

impl ItemUnits {
    /// From a request: `unit`, `packages` and, for something kept in one kind of unit and sold in another, `relation`.
    pub fn stated(payload: &Value) -> Result<Self, StoreError> {
        let budget = &mut budget();
        let named = figure_of(payload, "unit")
            .ok_or_else(|| refused("Say in which unit the item is kept, such as item, kg or L."))?;
        let unit = bundled().read(&named, budget).map_err(said)?;
        if unit.alone().is_some_and(|one| one.zero.is_some()) {
            return Err(refused("Stock cannot be kept in degrees."));
        }
        let mut all = Self {
            unit,
            packages: PackageList::default(),
            relation: None,
        };
        if let Some(relation) = payload.get("relation").filter(|one| !one.is_null()) {
            let rate = quantity_of(relation, "quantity", "unit", budget)?.ok_or_else(|| {
                refused("Say how much one is of the other, such as 0.92 kg/L, and who says so.")
            })?;
            let source = figure_of(relation, "source").unwrap_or_default();
            all.relation = Some(Relation::new(rate, &source).map_err(said)?);
        }
        for package in rows(payload)? {
            all.add_package(package)?;
        }
        Ok(all)
    }

    /// From a record.
    pub fn of(item: &Value) -> Result<Self, StoreError> {
        let budget = &mut budget();
        let broken = |_| StoreError::Graph("the units of a stock item cannot be read".into());
        let reference = |text: &str, budget: &mut WorkBudget| {
            bundled().read_reference(text, budget).map_err(broken)
        };
        let mut packages = PackageList::default();
        for row in rows(item)? {
            let edition = |key: &str| u32::try_from(row[key].as_u64().unwrap_or(0)).unwrap_or(0);
            let contents = match field(row, "holds") {
                "varies" => Contents::Varies,
                "packages" => Contents::Packages(
                    row["count"].as_u64().unwrap_or(0),
                    PackageRef {
                        name: field(row, "of").to_owned(),
                        edition: edition("of_edition"),
                    },
                ),
                _ => {
                    let unit = reference(field(row, "of_reference"), budget)?;
                    Contents::Exactly(read_kept(row, "count", &unit, budget)?)
                }
            };
            Package::new(field(row, "name"), edition("edition"), contents)
                .and_then(|package| packages.add(package))
                .map_err(broken)?;
        }
        let relation = match item.get("relation").filter(|one| one.is_object()) {
            None => None,
            Some(row) => {
                let unit = reference(field(row, "reference"), budget)?;
                let rate = read_kept(row, "quantity", &unit, budget)?;
                Some(Relation::new(rate, field(row, "source")).map_err(broken)?)
            }
        };
        Ok(Self {
            unit: reference(field(item, "unit_reference"), budget)?,
            packages,
            relation,
        })
    }

    pub fn record(&self) -> Value {
        let packages: Vec<Value> = self
            .packages
            .all()
            .map(|one| {
                let mut row = json!({"name": one.id().name, "edition": one.id().edition});
                let more = match one.contents() {
                    Contents::Varies => vec![("holds", json!("varies"))],
                    Contents::Packages(count, inner) => vec![
                        ("holds", json!("packages")),
                        ("count", json!(count)),
                        ("of", json!(inner.name)),
                        ("of_edition", json!(inner.edition)),
                    ],
                    Contents::Exactly(quantity) => vec![
                        ("holds", json!("exactly")),
                        ("count", json!(kept(quantity))),
                        ("of", json!(quantity.unit().to_string())),
                        ("of_reference", json!(quantity.unit().reference())),
                    ],
                };
                for (key, value) in more {
                    row[key] = value;
                }
                row
            })
            .collect();
        json!({
            "unit": self.unit.to_string(),
            "unit_reference": self.unit.reference(),
            "packages": packages,
            "relation": self.relation.as_ref().map(|one| json!({
                "quantity": kept(one.rate()),
                "unit": one.rate().unit().to_string(),
                "reference": one.rate().unit().reference(),
                "source": one.source(),
            })),
        })
    }

    /// Adds `{"name": "carton", "holds": "12", "of": "bottle"}`. A package that is there already gets a new edition. Without `holds`, each
    /// one is measured when it comes in or goes out.
    pub fn add_package(&mut self, row: &Value) -> Result<(), StoreError> {
        let budget = &mut budget();
        let named = figure_of(row, "name").unwrap_or_default();
        let name = package_word(&named, budget)
            .ok_or_else(|| refused("A package is called bag, box, carton, crate or the like."))?;
        let contents = match (figure_of(row, "holds"), figure_of(row, "of")) {
            (None, None) => Contents::Varies,
            (Some(count), Some(of)) => {
                let inner = package_word(&of, budget)
                    .and_then(|word| self.packages.latest(&word).map(|one| one.id().clone()));
                match inner {
                    Some(inner) if inner.name != name => {
                        let count = count.parse().map_err(|_| {
                            refused("A package holds a whole number of smaller packages.")
                        })?;
                        Contents::Packages(count, inner)
                    }
                    _ => {
                        let unit = bundled().read(&of, budget).map_err(said)?;
                        let quantity = Quantity::parse(&count, unit, budget).map_err(said)?;
                        // what cannot be turned into the unit of the stock is found out now and not at the first sale
                        self.in_stock_unit(&quantity, None, budget)?;
                        Contents::Exactly(quantity)
                    }
                }
            }
            _ => {
                return Err(refused(
                    "Say how much a package holds and of what, such as 12 and bottle.",
                ))
            }
        };
        let edition = self
            .packages
            .latest(&name)
            .map_or(0, |one| one.id().edition);
        let edition = edition
            .checked_add(1)
            .ok_or_else(|| refused("too many changes"))?;
        let package = Package::new(&name, edition, contents).map_err(said)?;
        self.packages.add(package).map_err(said)
    }

    /// Reads `quantity` and `unit`, and for a package that is different each time `measured` and `measured_unit`.
    pub fn count(&self, payload: &Value, on: CivilDate) -> Result<Counted, StoreError> {
        let budget = &mut budget();
        let figure = figure_of(payload, "quantity").ok_or_else(|| refused("Say how much."))?;
        let named = figure_of(payload, "unit").unwrap_or_else(|| self.unit.to_string());
        let mut counted = Counted {
            stock: Quantity::new(Rational::from_integer(0.into()), self.unit.clone()),
            said_figure: figure.clone(),
            said_unit: named.clone(),
            package: None,
        };
        let word = package_word(&named, budget);
        let package = word.and_then(|word| self.packages.latest(&word));
        let quantity = match package {
            Some(package) => {
                counted.package = Some(package.id().to_string());
                let count = Quantity::parse(&figure, Unit::number(), budget).map_err(said)?;
                match package.contents() {
                    Contents::Varies => quantity_of(payload, "measured", "measured_unit", budget)?
                        .ok_or_else(|| {
                            refused(&format!(
                                "What a {} of this holds is not always the same. Say how much there is in all, in measured and measured_unit.",
                                package.id().name
                            ))
                        })?,
                    _ => self
                        .packages
                        .inside(count.value(), package.id(), budget)
                        .map_err(said)?,
                }
            }
            None => {
                let unit = bundled().read(&named, budget).map_err(said)?;
                Quantity::parse(&figure, unit, budget).map_err(said)?
            }
        };
        counted.stock = self.in_stock_unit(&quantity, Some(on), budget)?;
        if counted.stock.is_zero() || counted.stock.is_negative() {
            return Err(refused("The quantity has to be more than nothing."));
        }
        let whole = self
            .unit
            .alone()
            .is_some_and(|one| ["items", "livestock", "people"].contains(&one.kind.name()));
        let single = Unit::number();
        if whole && !counted.stock.is_whole() {
            return Err(refused(&format!(
                "{figure} {named} is not a whole number of {}.",
                self.unit
                    .alone()
                    .map_or(single.to_string(), |one| one.many.clone())
            )));
        }
        Ok(counted)
    }

    fn in_stock_unit(
        &self,
        quantity: &Quantity,
        on: Option<CivilDate>,
        budget: &mut WorkBudget,
    ) -> Result<Quantity, StoreError> {
        self.turned(quantity, &self.unit, on, budget)
    }

    /// Into any unit, with what is known about the item when the units alone are not enough.
    fn turned(
        &self,
        quantity: &Quantity,
        to: &Unit,
        on: Option<CivilDate>,
        budget: &mut WorkBudget,
    ) -> Result<Quantity, StoreError> {
        match (quantity.convert(to, budget), &self.relation) {
            (Err(UnitError::Incompatible { .. }), Some(relation)) => {
                // a relation of an item has no first or last day, so any day will do when none is known
                let any = CivilDate::new(2000, 1, 1)
                    .map_err(|error| StoreError::Graph(error.to_string()))?;
                let on = on.unwrap_or(any);
                quantity.by(relation, to, on, budget).map_err(said)
            }
            (answer, _) => answer.map_err(said),
        }
    }

    /// What there is, told in another unit or in packages.
    pub fn told_in(&self, held: &Quantity, named: &str) -> Result<Value, StoreError> {
        let budget = &mut budget();
        let package = package_word(named, budget).and_then(|word| self.packages.latest(&word));
        let Some(package) = package else {
            let unit = bundled().read(named, budget).map_err(said)?;
            let turned = self.turned(held, &unit, None, budget)?;
            return shown(&turned, budget);
        };
        let one = Rational::from_integer(1.into());
        let inside = self
            .packages
            .inside(&one, package.id(), budget)
            .map_err(said)?;
        let inside = self.in_stock_unit(&inside, None, budget)?;
        let count = held.over(&inside, budget).map_err(said)?;
        let mut answer = shown(&count, budget)?;
        answer["unit"] = json!(package.id().name);
        Ok(answer)
    }
}

/// `carton` for carton, cartons or Carton. Nothing for anything that is no package.
fn package_word(named: &str, budget: &mut WorkBudget) -> Option<String> {
    let unit = bundled().find(named, budget).ok()?;
    let id = unit.id.unit();
    (id.namespace() == "package").then(|| id.key().to_owned())
}

fn rows(record: &Value) -> Result<&[Value], StoreError> {
    match record.get("packages") {
        None | Some(Value::Null) => Ok(&[]),
        Some(Value::Array(rows)) => Ok(rows),
        Some(_) => Err(refused("packages has to be a list.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day() -> CivilDate {
        CivilDate::new(2027, 1, 5).expect("a day")
    }

    fn units(payload: Value) -> ItemUnits {
        let stated = ItemUnits::stated(&payload).expect("units");
        // what is kept is what was said
        let again = ItemUnits::of(&stated.record()).expect("read again");
        assert_eq!(again.record(), stated.record());
        again
    }

    fn count(units: &ItemUnits, figure: &str, unit: &str) -> Result<String, String> {
        let counted = units.count(&json!({"quantity": figure, "unit": unit}), day());
        counted
            .map(|one| kept(&one.stock))
            .map_err(|error| error.to_string())
    }

    #[test]
    fn any_unit_and_any_package_becomes_the_unit_of_the_stock() {
        let maize =
            units(json!({"unit": "kg", "packages": [{"name": "bag", "holds": "50", "of": "kg"}]}));
        for (figure, unit, stock) in [
            ("3", "bags", "150/1"),
            ("0.5", "bag", "25/1"),
            ("250", "g", "1/4"),
            ("1.2", "t", "1200/1"),
            ("7", "", "7/1"),
        ] {
            assert_eq!(
                count(&maize, figure, unit),
                Ok(stock.to_owned()),
                "{figure} {unit}"
            );
        }
        for (figure, unit) in [
            ("3", "sack"),
            ("3", "L"),
            ("3", "ton"),
            ("0", "kg"),
            ("-1", "kg"),
            ("x", "kg"),
        ] {
            assert!(count(&maize, figure, unit).is_err(), "{figure} {unit}");
        }
    }

    #[test]
    fn packages_in_packages_and_whole_items() {
        let beer = units(json!({"unit": "item", "packages": [
            {"name": "crate", "holds": "24", "of": "item"},
            {"name": "pallet", "holds": "40", "of": "crate"},
        ]}));
        assert_eq!(count(&beer, "2", "pallet"), Ok("1920/1".into()));
        assert_eq!(count(&beer, "0.5", "crates"), Ok("12/1".into()));
        assert_eq!(count(&beer, "2", "dozen"), Ok("24/1".into()));
        let half = count(&beer, "0.1", "crate").expect_err("not whole");
        assert!(half.contains("not a whole number of items"), "{half}");
    }

    #[test]
    fn a_liquid_is_sold_by_weight_only_with_what_a_litre_weighs() {
        let oil = |relation: Value| units(json!({"unit": "L", "relation": relation}));
        assert!(count(&oil(Value::Null), "46", "kg").is_err());
        let known = oil(json!({"quantity": "0.92", "unit": "kg/L", "source": "the supplier"}));
        assert_eq!(count(&known, "46", "kg"), Ok("50/1".into()));
        let nobody = json!({"unit": "L", "relation": {"quantity": "0.92", "unit": "kg/L"}});
        assert!(ItemUnits::stated(&nobody).is_err());
    }

    #[test]
    fn a_package_that_varies_is_weighed_each_time() {
        let potatoes = units(json!({"unit": "kg", "packages": [{"name": "sack"}]}));
        assert!(count(&potatoes, "2", "sack").is_err());
        let weighed =
            json!({"quantity": 2, "unit": "sack", "measured": "101.5", "measured_unit": "kg"});
        let counted = potatoes.count(&weighed, day()).expect("counted");
        assert_eq!(kept(&counted.stock), "203/2");
        assert_eq!(counted.package.as_deref(), Some("sack@1"));
    }

    #[test]
    fn a_package_that_cannot_hold_the_item_is_refused_at_once() {
        for wrong in [
            json!({"name": "bag", "holds": "5", "of": "L"}),
            json!({"name": "bag", "holds": "0", "of": "kg"}),
            json!({"name": "bag", "holds": "5"}),
            json!({"name": "spoon", "holds": "5", "of": "g"}),
            json!({"name": "bag", "holds": "2", "of": "bag"}),
        ] {
            let item = json!({"unit": "kg", "packages": [wrong]});
            assert!(ItemUnits::stated(&item).is_err(), "{item}");
        }
    }

    #[test]
    fn stock_is_told_in_the_unit_that_is_asked() {
        let maize =
            units(json!({"unit": "kg", "packages": [{"name": "bag", "holds": "50", "of": "kg"}]}));
        let held = maize
            .count(&json!({"quantity": "125"}), day())
            .expect("counted")
            .stock;
        let told = |unit| maize.told_in(&held, unit).expect("told");
        assert_eq!(
            told("bags"),
            json!({"quantity": "2.5", "unit": "bag", "exact": true})
        );
        assert_eq!(
            told("t"),
            json!({"quantity": "0.125", "unit": "t", "exact": true})
        );
        assert_eq!(
            told("lb"),
            json!({"quantity": "275.577828", "unit": "lb", "exact": false})
        );
        assert!(maize.told_in(&held, "L").is_err());
    }
}
