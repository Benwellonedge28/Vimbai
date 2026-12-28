//! What the Book stated for a run, read and checked before anything is worked out.

use std::collections::BTreeSet;

use serde_json::{json, Value};
use vimbai_common::Money;
use vimbai_store::read::{money, or_default, refused, text};
use vimbai_store::StoreError;

/// What an item does to a person's pay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// Added to what the person earns.
    Earning,
    /// Taken off what the person is paid.
    Deduction,
    /// Paid by the employer on top. It costs the business and never touches the person's pay.
    Employer,
}

impl Effect {
    fn read(word: &str) -> Option<Self> {
        match word {
            "earning" => Some(Self::Earning),
            "deduction" => Some(Self::Deduction),
            "employer" => Some(Self::Employer),
            _ => None,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Earning => "earning",
            Self::Deduction => "deduction",
            Self::Employer => "employer",
        }
    }
}

/// Who a deduction is held for. The books keep these apart, so a deduction says which it is.
pub const HELD_FOR: [&str; 5] = [
    "income_tax",
    "social_security",
    "pension",
    "medical_aid",
    "other",
];

/// How much an item comes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Size {
    Amount(Money),
    /// A percentage of the person's gross pay, of no more than `up_to` of it when a ceiling is stated.
    Percent {
        rate: Money,
        up_to: Option<Money>,
    },
}

/// One line of a payslip, as stated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub effect: Effect,
    /// One of [`HELD_FOR`] on a deduction, and empty on anything else.
    pub held_for: String,
    pub size: Size,
}

/// One person on the run. `person_id` points at whoever keeps the staff list; Payroll keeps no list of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub person_id: String,
    pub name: String,
    pub items: Vec<Item>,
}

/// The month a run is for, as `2026-11`.
pub fn period_of(payload: &Value) -> Result<String, StoreError> {
    let stated = text(payload, "period");
    let period = stated.trim();
    let written_right = period.len() == 7
        && vimbai_common::dates::day_of(&format!("{period}-01"))
            .is_some_and(|day| vimbai_common::dates::date_of(day) == format!("{period}-01"));
    if !written_right {
        return Err(refused(
            "Say which month the run is for, as a period such as 2026-11.",
        ));
    }
    Ok(period.to_string())
}

/// The people on a run and every item that applies to each.
///
/// `for_everyone` is written once and applies to each person. A person's own item with the same name takes its place, so
/// somebody who is exempt is given that item at nothing.
pub fn people(payload: &Value, places: i64) -> Result<Vec<Person>, StoreError> {
    let shared = items(payload.get("for_everyone"), "everyone", places)?;
    let stated = payload
        .get("people")
        .and_then(Value::as_array)
        .filter(|people| !people.is_empty())
        .ok_or_else(|| refused("A pay run needs at least one person on it."))?;
    let mut seen = BTreeSet::new();
    let mut read = Vec::with_capacity(stated.len());
    for person in stated {
        let name = text(person, "name").trim().to_string();
        if name.is_empty() {
            return Err(refused("Everybody on a pay run needs a name."));
        }
        let person_id = or_default(person, "person_id", &name).trim().to_string();
        if !seen.insert(person_id.clone()) {
            return Err(refused(&format!(
                "{name} is on this run twice. If they are two people, give each a person_id."
            )));
        }
        let mut own = items(person.get("items"), &name, places)?;
        for item in &shared {
            if !own.iter().any(|held| held.name == item.name) {
                own.push(item.clone());
            }
        }
        read.push(Person {
            person_id,
            name,
            items: own,
        });
    }
    Ok(read)
}

fn items(stated: Option<&Value>, whose: &str, places: i64) -> Result<Vec<Item>, StoreError> {
    let rows = match stated {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(rows)) => rows,
        Some(_) => return Err(refused(&format!("The items for {whose} must be a list."))),
    };
    let mut read: Vec<Item> = Vec::with_capacity(rows.len());
    for row in rows {
        let item = item(row, whose, places)?;
        if read.iter().any(|held| held.name == item.name) {
            return Err(refused(&format!(
                "{} is listed twice for {whose}, so it would be counted twice.",
                item.name
            )));
        }
        read.push(item);
    }
    Ok(read)
}

fn item(row: &Value, whose: &str, places: i64) -> Result<Item, StoreError> {
    let name = text(row, "name").trim().to_string();
    if name.is_empty() {
        return Err(refused(&format!("An item for {whose} has no name.")));
    }
    let what = format!("{name} for {whose}");
    let effect = Effect::read(&text(row, "effect")).ok_or_else(|| {
        refused(&format!(
            "Say what {what} does: earning, deduction or employer."
        ))
    })?;
    let held_for = text(row, "held_for");
    match effect {
        Effect::Deduction if !HELD_FOR.contains(&held_for.as_str()) => {
            return Err(refused(&format!(
                "Say who {what} is held for: {}.",
                HELD_FOR.join(", ")
            )));
        }
        Effect::Earning | Effect::Employer if !held_for.is_empty() => {
            return Err(refused(&format!(
                "{what} is not a deduction, so it is not held for anybody."
            )));
        }
        _ => {}
    }
    let has = |key: &str| row.get(key).is_some_and(|value| !value.is_null());
    let size = match (has("amount"), has("percent")) {
        (true, false) => {
            if has("up_to") {
                return Err(refused(&format!(
                    "{what} is an amount, so a ceiling has nothing to limit."
                )));
            }
            Size::Amount(stated_money(row, "amount", &what, places)?)
        }
        (false, true) if effect == Effect::Earning => {
            return Err(refused(&format!(
                "{what} is what they earn, so give it as an amount."
            )));
        }
        (false, true) => {
            let rate = not_negative(money(row, "percent")?, &what)?;
            if rate > Money::from_i64(100) {
                return Err(refused(&format!("{what} is more than 100 percent.")));
            }
            let up_to = match has("up_to") {
                true => Some(stated_money(row, "up_to", &what, places)?),
                false => None,
            };
            Size::Percent { rate, up_to }
        }
        _ => {
            return Err(refused(&format!(
                "Give {what} either an amount or a percent, and not both."
            )));
        }
    };
    Ok(Item {
        name,
        effect,
        held_for,
        size,
    })
}

fn not_negative(figure: Money, what: &str) -> Result<Money, StoreError> {
    if figure.is_negative() {
        return Err(refused(&format!("{what} cannot be less than nothing.")));
    }
    Ok(figure)
}

/// An amount somebody typed. One finer than the money has coins for is refused, because rounding it would change it.
fn stated_money(row: &Value, key: &str, what: &str, places: i64) -> Result<Money, StoreError> {
    let figure = not_negative(money(row, key)?, what)?;
    if figure.round(places) != figure {
        return Err(refused(&format!(
            "{what} has more decimal places than this money has."
        )));
    }
    Ok(figure)
}

/// The statement as it is kept on the run, so the run can be shown and changed as it was entered.
pub fn kept(payload: &Value) -> Value {
    json!({
        "for_everyone": payload.get("for_everyone").cloned().unwrap_or_else(|| json!([])),
        "people": payload.get("people").cloned().unwrap_or_else(|| json!([])),
    })
}
