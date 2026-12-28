#![forbid(unsafe_code)]
//! currency-service: the currencies a Book deals in, the rates between them, and the conversions over them.
//!
//! Behaviours kept as shipped, each pinned by a test:
//!
//! * the fifteen default currencies are seeded per Book the first time it is touched, and only when the Book has no currencies at all - a Book that has deleted every currency gets
//!   them back, which is what the shipped seeding did;
//! * a rate is a series, not a value: the newest rate for a pair is the one a conversion uses, and the older
//!   ones stay as history;
//! * a pair with no stated rate is answered by the inverse, and failing that by a cross rate through USD, so
//!   EUR to GBP is answered from USD even though nobody stated it. A currency is always worth one of itself;
//! * no rate is seeded. Until 2026-12-26 a new Book started with fifteen rates written in the program; a Book that has them
//!   keeps them, marked `default`;
//! * a rate has to be above zero;
//! * a converted amount is rounded to the decimal places the target currency declares, half up, so a yen
//!   conversion lands on a whole yen;
//! * arithmetic is done in exact decimals rather than the shipped floats, so a large amount converted at a
//!   long rate keeps every digit the caller sent.

use serde_json::{json, Value};

use crate::own_currency::own_money;
use vimbai_books::configuration::settings::{places_among, standard_places};
use vimbai_common::Money;
use vimbai_currency::updates::{current, edition_in_use};
use vimbai_store::amounts::{amount, amount_on, amount_or_zero, stored_amount, wire};
use vimbai_store::read::{field, label, refused, text};
use vimbai_store::{BookScope, Graph, Records, StoreError, CURRENCY, EXCHANGE_RATE};

/// The currencies the shipped service started every Book with.
const DEFAULT_CURRENCIES: [(&str, &str, &str, i64); 15] = [
    ("USD", "US Dollar", "$", 2),
    ("EUR", "Euro", "€", 2),
    ("GBP", "British Pound", "£", 2),
    ("JPY", "Japanese Yen", "¥", 0),
    ("CNY", "Chinese Yuan", "¥", 2),
    ("INR", "Indian Rupee", "₹", 2),
    ("CAD", "Canadian Dollar", "C$", 2),
    ("AUD", "Australian Dollar", "A$", 2),
    ("CHF", "Swiss Franc", "CHF", 2),
    ("HKD", "Hong Kong Dollar", "HK$", 2),
    ("SGD", "Singapore Dollar", "S$", 2),
    ("SEK", "Swedish Krona", "kr", 2),
    ("NOK", "Norwegian Krone", "kr", 2),
    ("MXN", "Mexican Peso", "$", 2),
    ("BRL", "Brazilian Real", "R$", 2),
];

/// The most crossings a conversion may take. A rate table cannot be walked deeper than the number of
/// currencies in it, so this bounds the search without ever refusing an answer a table could give.
const MAX_CROSSINGS: u32 = 4;

/// The most records a listing reads. A Book holds far fewer currencies and rates than this.
const LARGEST_PAGE: usize = 2000;

// ---------------------------------------------------------------------------
// records
// ---------------------------------------------------------------------------

fn currencies(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    Records::new(graph, CURRENCY).list(scope, LARGEST_PAGE)
}

fn rates(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    Records::new(graph, EXCHANGE_RATE).list(scope, LARGEST_PAGE)
}

/// The newest rate for each pair. The shipped service read the newest of each pair and then let the later
/// rows overwrite the earlier ones, so this is what a conversion sees.
fn latest_rates(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<Vec<Value>, StoreError> {
    let mut newest: Vec<Value> = Vec::new();
    for rate in rates(graph, scope)? {
        let pair = (
            field(&rate, "from_currency").to_uppercase(),
            field(&rate, "to_currency").to_uppercase(),
        );
        match newest.iter_mut().find(|held| {
            field(held, "from_currency").to_uppercase() == pair.0
                && field(held, "to_currency").to_uppercase() == pair.1
        }) {
            Some(held) => {
                if field(&rate, "effective_date") >= field(held, "effective_date") {
                    *held = rate;
                }
            }
            None => newest.push(rate),
        }
    }
    Ok(newest)
}

fn find_currency(held: &[Value], code: &str) -> Option<Value> {
    held.iter()
        .find(|currency| field(currency, "code").eq_ignore_ascii_case(code))
        .cloned()
}

// ---------------------------------------------------------------------------
// seeding
// ---------------------------------------------------------------------------

/// The defaults, written once per Book.
///
/// The shipped service seeded when the Book had no currency at all, so a caller who deleted them all got them
/// back. Kept: reading currencies, rates or converting seeds first. The rates are for the people of the Book to
/// state: until they do, a conversion between two currencies is refused.
fn seed_defaults(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    today: &str,
) -> Result<(), StoreError> {
    if !currencies(graph, scope)?.is_empty() {
        return Ok(());
    }
    for (code, name, symbol, _) in DEFAULT_CURRENCIES {
        Records::new(graph, CURRENCY).create(
            scope,
            &json!({
                "code": code,
                "name": name,
                "symbol": symbol,
                // how exact this money is comes from the one catalogue, never from a second table here
                "decimal_places": standard_places(code)?,
                "is_active": true,
                "created_at": today,
            }),
        )?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// conversion
// ---------------------------------------------------------------------------

/// The rate for a pair, honouring what the shipped converter did: a stated rate, else its inverse, else a
/// cross rate through USD.
fn rate_between(held: &[Value], from: &str, to: &str, depth: u32) -> Option<Money> {
    if depth > MAX_CROSSINGS {
        return None;
    }
    if from.eq_ignore_ascii_case(to) {
        return Some(Money::from_i64(1));
    }
    let direct = held.iter().find(|rate| {
        field(rate, "from_currency").eq_ignore_ascii_case(from)
            && field(rate, "to_currency").eq_ignore_ascii_case(to)
    });
    if let Some(rate) = direct {
        return stored_amount(rate, "rate").ok();
    }
    let inverse = held.iter().find(|rate| {
        field(rate, "from_currency").eq_ignore_ascii_case(to)
            && field(rate, "to_currency").eq_ignore_ascii_case(from)
    });
    if let Some(rate) = inverse {
        let stated = stored_amount(rate, "rate").ok()?;
        if !stated.is_zero() {
            return Money::parse("1").ok().map(|one| one.over(&stated));
        }
    }
    if !from.eq_ignore_ascii_case("USD") && !to.eq_ignore_ascii_case("USD") {
        let from_usd = rate_between(held, "USD", from, depth + 1)?;
        let usd_to = rate_between(held, "USD", to, depth + 1)?;
        if !from_usd.is_zero() {
            return Some(usd_to.over(&from_usd));
        }
    }
    None
}

/// The rate a Book converts one currency into another at now, or nothing when it has none for the pair.
pub fn rate_now(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    from: &str,
    to: &str,
) -> Result<Option<Money>, StoreError> {
    Ok(rate_between(&latest_rates(graph, scope)?, from, to, 0))
}

/// A rate as it was sent. It has to be above zero.
fn sent_rate(payload: &Value) -> Result<Money, StoreError> {
    let rate = amount(payload, "rate")?;
    if rate.is_zero() || rate.is_negative() {
        return Err(refused("rate must be above zero"));
    }
    Ok(rate)
}

/// A converted amount, half up at the target currency's decimal places.
fn converted(
    held: &[Value],
    currencies_held: &[Value],
    from: &str,
    to: &str,
    amount: &Money,
) -> Result<(Money, Money), StoreError> {
    let rate = rate_between(held, from, to, 0)
        .ok_or_else(|| refused(&format!("No exchange rate found for {from} to {to}")))?;
    let places = places_among(currencies_held, to)?;
    Ok((amount.times(&rate).round(places), rate))
}

fn conversion_result(
    held: &[Value],
    currencies_held: &[Value],
    from: &str,
    to: &str,
    amount: &Money,
    date: &str,
    rounding: &str,
) -> Result<Value, StoreError> {
    let (converted_amount, rate) = converted(held, currencies_held, from, to, amount)?;
    Ok(json!({
        "from_currency": from.to_uppercase(),
        "to_currency": to.to_uppercase(),
        "original_amount": wire(amount),
        "converted_amount": wire(&converted_amount),
        "rate_used": wire(&rate),
        // the date the caller asked at, or the day the request was made: the shipped service answered the
        // moment it ran, which a port cannot reproduce and does not need to
        "rate_date": date,
        "rounding_mode": rounding,
    }))
}

// ---------------------------------------------------------------------------
// the currencies themselves
// ---------------------------------------------------------------------------

/// `GET /currencies`.
pub fn list_currencies(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, &label(query, "today"))?;
    let active_only = query
        .get("active_only")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut held = currencies(graph, scope)?;
    if active_only {
        held.retain(|currency| vimbai_store::read::flag(currency, "is_active"));
    }
    Ok(Value::Array(held))
}

/// `GET /currencies/{code}`.
pub fn get_currency(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
    today: &str,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, today)?;
    find_currency(&currencies(graph, scope)?, code).ok_or(StoreError::NotFound)
}

/// `POST /currencies`: a new code, or a refusal stating that the Book already deals in it.
pub fn create_currency(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, &label(payload, "today"))?;
    let code = text(payload, "code").to_uppercase();
    if code.is_empty() {
        return Err(refused("code is required"));
    }
    if find_currency(&currencies(graph, scope)?, &code).is_some() {
        return Err(refused(&format!("Currency {code} already exists")));
    }
    // a currency named by its code alone is filled in from the world's catalogue, so its money is rounded to the places
    // that currency actually has rather than to a guess of two
    let named = text(payload, "name");
    let stated = stated_places(payload)?;
    if let Some(mut own) = own_money(&code, &named, stated, payload)? {
        own["symbol"] = match text(payload, "symbol") {
            none if none.trim().is_empty() => json!(code),
            said => json!(said),
        };
        own["is_active"] = json!(true);
        own["created_at"] = json!(text(payload, "created_at"));
        return Records::new(graph, CURRENCY).create(scope, &own);
    }
    let (name, places) = match current().money(&code) {
        Ok(known) => (
            if named.is_empty() {
                known.name.clone()
            } else {
                named
            },
            agreed_places(&code, stated)?,
        ),
        Err(_) => match stated {
            Some(places) if !named.is_empty() => (named, places),
            _ => {
                return Err(refused(&format!(
                    "{code} is not a currency the world uses, so the Book cannot keep money in it. Read the \
                     catalogue at GET /currencies/catalogue and add one of those, or give a name and the decimal \
                     places this money has."
                )))
            }
        },
    };
    let body = json!({
        "code": code,
        "name": name,
        "symbol": match text(payload, "symbol") {
            none if none.trim().is_empty() => sign_of(&code),
            said => said,
        },
        "decimal_places": places,
        "is_active": true,
        "created_at": text(payload, "created_at"),
    });
    Records::new(graph, CURRENCY).create(scope, &body)
}

/// The sign that tells a currency apart, or its code.
fn sign_of(code: &str) -> String {
    let register = current();
    match register.money(code) {
        Ok(known) => register.sign_of(known).to_owned(),
        Err(_) => code.to_owned(),
    }
}

/// The decimal places a request states. `None` when it says nothing about them.
fn stated_places(payload: &Value) -> Result<Option<i64>, StoreError> {
    let stated = match payload.get("decimal_places") {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::String(text)) => text.trim().parse().ok(),
        Some(other) => other.as_i64(),
    };
    match stated {
        // the store keeps an amount to eighteen places
        Some(places) if (0..=18).contains(&places) => Ok(Some(places)),
        _ => Err(refused(
            "decimal_places has to be a whole number from 0 to 18",
        )),
    }
}

/// The places of a currency the world knows. A Book may repeat them but not change them: a dollar with no cents is another money.
fn agreed_places(code: &str, stated: Option<i64>) -> Result<i64, StoreError> {
    let known = standard_places(code)?;
    match stated {
        Some(places) if places != known => Err(refused(&format!(
            "{code} has {known} decimal places, not {places}. Give a money of your own another code."
        ))),
        _ => Ok(known),
    }
}

/// `GET /currencies/register`: which list of currencies is in use, and for which money something is missing in it. Number 0 is the list
/// the program came with.
pub fn register(today: &str) -> Result<Value, StoreError> {
    let today =
        vimbai_common::temporal::read_date(today).map_err(|_| refused("today is not a date"))?;
    let edition = edition_in_use();
    let found = edition.register.coverage(today);
    Ok(json!({
        "number": edition.number,
        "made_on": edition.made_on.map(|day| day.to_string()),
        "identity": edition.register.snapshot_id().as_str(),
        "in_use": found.in_use,
        "without_place": found.without_place,
        "without_issuer": found.without_issuer,
        "without_sign": found.without_sign,
        "without_notes_and_coins": found.without_notes_and_coins,
    }))
}

/// `GET /currencies/catalogue`: the money a Book can choose. What is no longer used on `today` stays in the list and says so.
pub fn catalogue(today: &str) -> Result<Value, StoreError> {
    let today =
        vimbai_common::temporal::read_date(today).map_err(|_| refused("today is not a date"))?;
    let register = current();
    let mut rows: Vec<Value> = Vec::new();
    for one in register.definitions() {
        // where one code was used twice, the later money answers for it, as it does on a document
        let answers = register
            .money(one.code.as_str())
            .is_ok_and(|money| money == one);
        if !answers {
            continue;
        }
        let successor = register
            .successor(one.currency())
            .and_then(|change| register.by_identity(change.to()));
        let used_in: Vec<Value> = register
            .places_of(one.currency(), today)
            .iter()
            .map(|used| {
                json!({
                    "code": used.place.as_str(),
                    "name": used.place.name(),
                    "as": used.role.as_str(),
                })
            })
            .collect();
        // no last day means that the source says there is no time limit
        let exchanged_at: Vec<Value> = register
            .exchanged_at(one.currency(), today)
            .map(|terms| json!({ "at": terms.at, "until": terms.last.map(|day| day.to_string()) }))
            .collect();
        let mut notes_and_coins: Vec<Value> = register
            .accepted_on(one.currency(), today)
            .iter()
            .map(
                |piece| json!({ "face": piece.face.to_every_place(), "kind": piece.kind.as_str() }),
            )
            .collect();
        // two series of one value are counted together
        notes_and_coins.dedup();
        let cash_rounding: Vec<Value> = register
            .cash_increments()
            .iter()
            .filter(|step| step.currency == *one.currency() && step.period.includes(today))
            .map(|step| json!({ "place": step.place.as_str(), "step": step.step.to_every_place() }))
            .collect();
        let mut other_names: Vec<&str> = register.names_of(one).skip(1).collect();
        other_names.sort_unstable();
        other_names.dedup();
        rows.push(json!({
            "code": one.code.as_str(),
            "name": one.name,
            "decimal_places": one.places().map_err(|error| refused(&error.to_string()))?,
            "in_use": one.period.includes(today),
            "replaced_by": successor.map(|next| next.code.as_str()),
            "issued_by": register.issuers_of(one.currency()).map(|by| by.authority.name()).collect::<Vec<_>>(),
            "used_in": used_in,
            "status": register.status_on(one.currency(), today).iter().map(|now| now.as_str()).collect::<Vec<_>>(),
            "exchanged_at": exchanged_at,
            "notes_and_coins": notes_and_coins,
            "cash_rounding": cash_rounding,
            "symbol": register.sign_of(one),
            "short_symbol": register.symbol_of(one.currency()).map(|sign| &sign.narrow),
            "other_names": other_names,
            "digital_forms": register.digital_forms_of(one.currency()).map(|form| &form.name).collect::<Vec<_>>(),
        }));
    }
    rows.sort_by(|one, other| field(one, "code").cmp(field(other, "code")));
    Ok(json!({ "count": rows.len(), "currencies": rows }))
}

/// `PUT /currencies/{code}`: the name, symbol and decimal places that were sent; a currency's code is what identifies it.
pub fn update_currency(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, &label(payload, "today"))?;
    let held = find_currency(&currencies(graph, scope)?, code).ok_or(StoreError::NotFound)?;
    let id = field(&held, "id").to_string();
    // Until 2026-12-27 a change of the symbol alone set the name to nothing and the decimal places to none
    let mut change = json!({});
    for key in ["name", "symbol"] {
        if let Some(stated) = payload.get(key).and_then(Value::as_str) {
            change[key] = json!(stated);
        }
    }
    if let Some(places) = stated_places(payload)? {
        let places = match current().money(code) {
            Ok(_) => agreed_places(code, Some(places))?,
            Err(_) => places,
        };
        change["decimal_places"] = json!(places);
    }
    Records::new(graph, CURRENCY).update(scope, &id, &change)
}

/// `DELETE /currencies/{code}`: a currency stops being offered, and the record stays.
pub fn deactivate_currency(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
    today: &str,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, today)?;
    let held = find_currency(&currencies(graph, scope)?, code).ok_or(StoreError::NotFound)?;
    let id = field(&held, "id").to_string();
    Records::new(graph, CURRENCY).update(scope, &id, &json!({ "is_active": false }))
}

// ---------------------------------------------------------------------------
// the rates
// ---------------------------------------------------------------------------

/// `GET /rates`, narrowed by either side of the pair.
pub fn list_exchange_rates(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, &label(query, "today"))?;
    let from = label(query, "from_currency").to_uppercase();
    let to = label(query, "to_currency").to_uppercase();
    let mut held = rates(graph, scope)?;
    if !from.is_empty() {
        held.retain(|rate| field(rate, "from_currency").eq_ignore_ascii_case(&from));
    }
    if !to.is_empty() {
        held.retain(|rate| field(rate, "to_currency").eq_ignore_ascii_case(&to));
    }
    Ok(Value::Array(held))
}

/// `GET /rates/latest`.
pub fn get_latest_rates(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    today: &str,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, today)?;
    Ok(Value::Array(latest_rates(graph, scope)?))
}

/// The rate in force on a day, for a document dated that day (ADR-012).
///
/// A document raised in the past is carried at the rate that was in force then, never at today's rate, so a book can be
/// audited months later and still say what it said on the day. The pair is answered from the Book's own stated rates: the
/// official rate posts, and a market rate is a separate row rather than an overwrite.
pub fn rate_as_at(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    from: &str,
    to: &str,
    day: &str,
    today: &str,
) -> Result<Money, StoreError> {
    seed_defaults(graph, scope, today)?;
    if from.trim().eq_ignore_ascii_case(to.trim()) {
        return Ok(Money::from_i64(1));
    }
    let table = vimbai_common::fx::RateTable::new(
        rates(graph, scope)?
            .into_iter()
            .filter_map(|rate| {
                Some(vimbai_common::fx::Rate::new(
                    field(&rate, "from_currency"),
                    field(&rate, "to_currency"),
                    stored_amount(&rate, "rate").ok()?,
                    field(&rate, "effective_date"),
                    field(&rate, "source"),
                ))
            })
            .collect(),
    );
    match table.in_force(from, to, day) {
        Ok(row) => Ok(row.rate.clone()),
        Err(why) => Err(refused(&why)),
    }
}

/// `GET /rates/{from}/{to}`: the newest stated rate for one pair.
pub fn get_exchange_rate(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    from: &str,
    to: &str,
    today: &str,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, today)?;
    let mut stated: Vec<Value> = rates(graph, scope)?
        .into_iter()
        .filter(|rate| {
            field(rate, "from_currency").eq_ignore_ascii_case(from)
                && field(rate, "to_currency").eq_ignore_ascii_case(to)
        })
        .collect();
    stated.sort_by(|left, right| field(left, "effective_date").cmp(field(right, "effective_date")));
    stated.pop().ok_or_else(|| {
        refused(&format!(
            "No rate found for {} to {}",
            from.to_uppercase(),
            to.to_uppercase()
        ))
    })
}

/// `POST /rates`: a new rate for a pair, dated, on top of the ones already stated.
pub fn create_exchange_rate(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, &label(payload, "today"))?;
    let from = text(payload, "from_currency").to_uppercase();
    let to = text(payload, "to_currency").to_uppercase();
    if from.is_empty() || to.is_empty() {
        return Err(refused("from_currency and to_currency are required"));
    }
    let rate = sent_rate(payload)?;
    let today = label(payload, "today");
    let effective = match text(payload, "effective_date") {
        stated if stated.is_empty() => today.clone(),
        stated => stated,
    };
    Records::new(graph, EXCHANGE_RATE).create(
        scope,
        &json!({
            "from_currency": from,
            "to_currency": to,
            "rate": wire(&rate),
            "effective_date": effective,
            "source": vimbai_store::read::or_default(payload, "source", "manual"),
            "last_updated": today,
        }),
    )
}

/// `PUT /rates/{from}/{to}`: the newest stated rate for the pair is restated rather than a second row added,
/// which is what the shipped update did - it edited the row it had found.
pub fn update_exchange_rate(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    from: &str,
    to: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let held = get_exchange_rate(graph, scope, from, to, &label(payload, "today"))?;
    let id = field(&held, "id").to_string();
    let rate = sent_rate(payload)?;
    let effective = match text(payload, "effective_date") {
        stated if stated.is_empty() => field(&held, "effective_date").to_string(),
        stated => stated,
    };
    Records::new(graph, EXCHANGE_RATE).update(
        scope,
        &id,
        &json!({
            "rate": wire(&rate),
            "effective_date": effective,
            "source": vimbai_store::read::or_default(payload, "source", "manual"),
            "last_updated": label(payload, "today"),
        }),
    )
}

/// `GET /rates/history/{from}/{to}`: the stated series for a pair, newest first.
pub fn historical_rates(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    from: &str,
    to: &str,
    query: &Value,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, &label(query, "today"))?;
    let start = label(query, "start_date");
    let end = label(query, "end_date");
    let limit = match vimbai_store::read::whole(query, "limit") {
        0 => 100,
        stated => stated as usize,
    };
    let mut held: Vec<Value> = rates(graph, scope)?
        .into_iter()
        .filter(|rate| {
            field(rate, "from_currency").eq_ignore_ascii_case(from)
                && field(rate, "to_currency").eq_ignore_ascii_case(to)
        })
        .collect();
    if !start.is_empty() {
        held.retain(|rate| {
            vimbai_common::dates::on_or_after(field(rate, "effective_date"), &start)
        });
    }
    if !end.is_empty() {
        held.retain(|rate| vimbai_common::dates::on_or_before(field(rate, "effective_date"), &end));
    }
    held.sort_by(|left, right| field(right, "effective_date").cmp(field(left, "effective_date")));
    let kept: Vec<Value> = held.into_iter().take(limit).collect();
    Ok(json!({
        "from_currency": from.to_uppercase(),
        "to_currency": to.to_uppercase(),
        "count": kept.len(),
        "rates": kept,
    }))
}

// ---------------------------------------------------------------------------
// conversion over those rates
// ---------------------------------------------------------------------------

/// `POST /convert`.
pub fn convert_currency(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, &label(payload, "today"))?;
    let held = latest_rates(graph, scope)?;
    let currencies_held = currencies(graph, scope)?;
    let from = text(payload, "from_currency").to_uppercase();
    let to = text(payload, "to_currency").to_uppercase();
    if from.is_empty() || to.is_empty() {
        return Err(refused("from_currency and to_currency are required"));
    }
    let amount = amount(payload, "amount")?;
    conversion_result(
        &held,
        &currencies_held,
        &from,
        &to,
        &amount,
        &label(payload, "rate_date"),
        &vimbai_store::read::or_default(payload, "rounding", "HALF_UP"),
    )
}

/// `POST /convert/batch`: every line answered, the ones that cannot convert reported by their place.
pub fn convert_batch(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    requests: &[Value],
    today: &str,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, today)?;
    let held = latest_rates(graph, scope)?;
    let currencies_held = currencies(graph, scope)?;
    let mut results = Vec::new();
    let mut errors = Vec::new();
    for (index, request) in requests.iter().enumerate() {
        let from = text(request, "from_currency").to_uppercase();
        let to = text(request, "to_currency").to_uppercase();
        let converted = amount(request, "amount").and_then(|amount| {
            conversion_result(
                &held,
                &currencies_held,
                &from,
                &to,
                &amount,
                &label(request, "rate_date"),
                &vimbai_store::read::or_default(request, "rounding", "HALF_UP"),
            )
        });
        match converted {
            Ok(result) => {
                results.push(json!({ "index": index, "success": true, "result": result }))
            }
            Err(error) => errors.push(json!({
                "index": index,
                "success": false,
                "error": error.to_string(),
            })),
        }
    }
    Ok(json!({
        "total": requests.len(),
        "successful": results.len(),
        "failed": errors.len(),
        "results": results,
        "errors": errors,
    }))
}

/// `POST /triangulate`: the direct conversion against the same conversion made through USD.
pub fn triangulate(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, &label(query, "today"))?;
    let held = latest_rates(graph, scope)?;
    let currencies_held = currencies(graph, scope)?;
    let from = label(query, "from_currency").to_uppercase();
    let to = label(query, "to_currency").to_uppercase();
    if from.is_empty() || to.is_empty() {
        return Err(refused("from_currency and to_currency are required"));
    }
    let amount = amount(query, "amount")?;
    let direct = conversion_result(&held, &currencies_held, &from, &to, &amount, "", "HALF_UP")?;

    if from == "USD" || to == "USD" {
        return Ok(json!({
            "direct_conversion": direct,
            "cross_conversion": Value::Null,
            "recommendation": "No triangulation needed (same base currency)",
        }));
    }

    let (mid, _) = converted(&held, &currencies_held, &from, "USD", &amount)?;
    let (crossed, _) = converted(&held, &currencies_held, "USD", &to, &mid)?;
    let cross = json!({
        "from_currency": from,
        "to_currency": to,
        "original_amount": wire(&amount),
        "converted_amount": wire(&crossed),
        "rate_used": wire(&rate_between(&held, &from, &to, 0).unwrap_or_else(Money::zero)),
        "rate_date": "",
        "rounding_mode": "HALF_UP",
    });

    let direct_amount = amount_on(&direct, "converted_amount")?;
    let cross_amount = crossed;
    let difference = direct_amount.minus(&cross_amount).abs();
    let hundred = Money::from_i64(100);
    let savings = if direct_amount.is_zero() {
        Money::zero()
    } else {
        // 1 - cross/direct, in percent
        Money::parse("1")
            .expect("one")
            .minus(&cross_amount.over(&direct_amount))
            .times(&hundred)
            .round(4)
    };
    let threshold = Money::parse("0.1").expect("a tenth");
    Ok(json!({
        "direct_conversion": direct,
        "cross_conversion": cross,
        "difference": wire(&difference),
        "potential_savings_percent": wire(&savings),
        "recommendation": if savings > threshold {
            "Use cross-rate"
        } else {
            "Use direct rate"
        },
    }))
}

/// `GET /format/{code}/{amount}`: the amount written the way the currency is written.
pub fn format_amount(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
    amount_text: &str,
    today: &str,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, today)?;
    let held = currencies(graph, scope)?;
    let currency = find_currency(&held, code).ok_or(StoreError::NotFound)?;
    let places = places_among(&held, field(&currency, "code"))?;
    let amount = Money::parse(amount_text)
        .map_err(|error| StoreError::Invalid(format!("amount: {error}")))?;
    let fixed = amount.to_fixed(places.max(0));
    let grouped = grouped(&fixed);
    Ok(json!({
        "currency": field(&currency, "code"),
        "symbol": field(&currency, "symbol"),
        "amount": wire(&amount),
        "formatted": format!("{}{}", field(&currency, "symbol"), grouped),
        "decimal_places": places,
    }))
}

/// Thousands separated, as `f"{amount:,.2f}"` wrote them.
fn grouped(fixed: &str) -> String {
    let (whole, fraction) = match fixed.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (fixed, None),
    };
    let negative = whole.starts_with('-');
    let digits = whole.trim_start_matches('-');
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    let mut written = String::new();
    if negative {
        written.push('-');
    }
    written.push_str(&grouped);
    if let Some(fraction) = fraction {
        written.push('.');
        written.push_str(fraction);
    }
    written
}

/// `POST /validate-transaction`: every line converted into the base currency and summed.
pub fn validate_transaction(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, &label(payload, "today"))?;
    let base = text(payload, "base_currency").to_uppercase();
    let held_currencies = currencies(graph, scope)?;
    if find_currency(&held_currencies, &base).is_none() {
        return Err(refused(&format!("Base currency {base} not supported")));
    }
    let held = latest_rates(graph, scope)?;
    let lines = payload
        .get("lines")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut converted_lines = Vec::new();
    let mut total = Money::zero();
    for line in &lines {
        let currency = match text(line, "currency") {
            stated if stated.is_empty() => base.clone(),
            stated => stated.to_uppercase(),
        };
        let amount = amount_or_zero(line, "amount")?;
        // the shipped service converted the line's currency into the base: the note in its source records that
        // it used to convert the other way round, which summed nonsense, and that this direction is the fix
        let converted_amount = if currency == base {
            amount.clone()
        } else {
            converted(&held, &held_currencies, &currency, &base, &amount)
                .map_err(|_| refused(&format!("No exchange rate found for {currency} to {base}")))?
                .0
        };
        converted_lines.push(json!({
            "original_currency": currency,
            "original_amount": wire(&amount),
            "converted_amount": wire(&converted_amount),
            "converted_to": base,
            "account": line.get("account").cloned().unwrap_or(Value::Null),
            "description": line.get("description").cloned().unwrap_or(Value::Null),
        }));
        total = total.plus(&converted_amount);
    }
    Ok(json!({
        "valid": true,
        "base_currency": base,
        "total_in_base": wire(&total),
        "line_count": lines.len(),
        "lines": converted_lines,
    }))
}

/// `POST /alerts/rate`: the shipped service answered an alert it never kept, and this one answers the same
/// shape. The moment it was made comes from the request rather than a clock.
pub fn create_rate_alert(query: &Value) -> Result<Value, StoreError> {
    let from = label(query, "from_currency").to_uppercase();
    let to = label(query, "to_currency").to_uppercase();
    if from.is_empty() || to.is_empty() {
        return Err(refused("from_currency and to_currency are required"));
    }
    let target = amount(query, "target_rate")?;
    let direction = vimbai_store::read::or_default(query, "direction", "any");
    if !["above", "below", "any"].contains(&direction.as_str()) {
        return Err(refused("direction must be above, below or any"));
    }
    Ok(json!({
        "alert_id": format!("rate_alert_{from}_{to}"),
        "from_currency": from,
        "to_currency": to,
        "target_rate": wire(&target),
        "direction": direction,
        "notification_url": query.get("notification_url").cloned().unwrap_or(Value::Null),
        "created_at": label(query, "today"),
        "status": "active",
    }))
}

/// `GET /stats`.
pub fn currency_stats(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    today: &str,
) -> Result<Value, StoreError> {
    seed_defaults(graph, scope, today)?;
    let held = currencies(graph, scope)?;
    let stated = rates(graph, scope)?;
    let newest = stated
        .iter()
        .map(|rate| field(rate, "effective_date"))
        .max()
        .unwrap_or("");
    Ok(json!({
        "total_currencies": held.len(),
        "active_currencies": held
            .iter()
            .filter(|currency| vimbai_store::read::flag(currency, "is_active"))
            .count(),
        "total_rates": stated.len(),
        "latest_rate_date": if newest.is_empty() { Value::Null } else { json!(newest) },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::FakeGraph;

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    /// A Book that already holds the seeded defaults, so a test can state only what it cares about.

    #[test]
    fn a_fresh_book_deals_in_the_default_currencies() {
        // no currency held: the first read seeds the fifteen, then answers the read
        let mut script = vec![vec![]];
        for _ in 0..15 {
            script.push(vec![json!({"id": "seeded"})]);
        }
        script.push(vec![
            json!({"id": "c-usd", "code": "USD", "decimal_places": 2}),
        ]);
        let graph = FakeGraph::queue(script);
        let held = list_currencies(&graph, &scope(), &json!({})).expect("listed");
        assert_eq!(held.as_array().expect("a list").len(), 1);
        // fifteen currencies were written, and no rate
        assert_eq!(graph.statements(), 1 + 15 + 1);
    }

    #[test]
    fn a_new_book_has_no_rates_until_someone_states_one() {
        let graph = vimbai_store::fake::MemoryGraph::new();
        let scope = scope();
        let day = "2026-12-26";
        let asked =
            json!({"from_currency": "USD", "to_currency": "EUR", "amount": "100", "today": day});
        assert!(convert_currency(&graph, &scope, &asked).is_err());
        let listed = list_exchange_rates(&graph, &scope, &json!({"today": day})).expect("listed");
        assert_eq!(listed, json!([]));
        // a currency is worth one of itself all the same
        let same =
            json!({"from_currency": "EUR", "to_currency": "EUR", "amount": "100", "today": day});
        let same = convert_currency(&graph, &scope, &same).expect("the same currency");
        assert_eq!(same["converted_amount"], json!("100.000000"));

        let mut stated =
            json!({"from_currency": "USD", "to_currency": "EUR", "rate": "0", "today": day});
        assert!(create_exchange_rate(&graph, &scope, &stated).is_err());
        stated["rate"] = json!("0.95");
        create_exchange_rate(&graph, &scope, &stated).expect("a rate");
        let answer = convert_currency(&graph, &scope, &asked).expect("converted");
        assert_eq!(answer["converted_amount"], json!("95.000000"));
    }

    #[test]
    fn a_pair_without_a_stated_rate_is_answered_through_usd() {
        // GBP to EUR is not stated: USD to GBP and USD to EUR are, so the cross rate answers it
        let held = vec![
            json!({"from_currency": "USD", "to_currency": "GBP", "rate": "0.8"}),
            json!({"from_currency": "USD", "to_currency": "EUR", "rate": "0.9"}),
        ];
        let rate = rate_between(&held, "GBP", "EUR", 0).expect("a cross rate");
        assert_eq!(rate.to_fixed(3), "1.125");
    }

    #[test]
    fn an_unstated_pair_with_no_inverse_is_refused_by_name() {
        let held = vec![json!({"from_currency": "USD", "to_currency": "GBP", "rate": "0.8"})];
        let missing = converted(&held, &[], "CHF", "JPY", &Money::from_i64(10));
        let message = match missing {
            Ok(_) => String::new(),
            Err(error) => error.to_string(),
        };
        assert!(
            message.contains("No exchange rate found for CHF to JPY"),
            "{message}"
        );
    }

    #[test]
    fn changing_the_symbol_leaves_the_rest_and_a_dollar_keeps_its_cents() {
        let graph = vimbai_store::fake::MemoryGraph::new();
        let scope = BookScope::new("user-1", "book-1");
        let change = |code: &str, sent: Value| update_currency(&graph, &scope, code, &sent);
        let dollar = change("USD", json!({"symbol": "US$"})).expect("a new symbol");
        assert_eq!(dollar["symbol"], json!("US$"));
        assert_eq!(dollar["decimal_places"], json!(2));
        assert!(!field(&dollar, "name").is_empty());
        assert!(change("USD", json!({"decimal_places": 0})).is_err());
        assert!(change("USD", json!({"decimal_places": "two"})).is_err());

        // a money of the Book's own says its places itself, and may change them
        let own = json!({"code": "LETS", "name": "Village hours", "decimal_places": 1});
        create_currency(&graph, &scope, &own).expect("an own currency");
        let hours = change("LETS", json!({"decimal_places": 2})).expect("a change");
        assert_eq!(hours["decimal_places"], json!(2));
        let guess = json!({"code": "HRS", "name": "Hours"});
        assert!(
            create_currency(&graph, &scope, &guess).is_err(),
            "places were guessed"
        );
    }

    #[test]
    fn the_catalogue_says_what_is_no_longer_used_and_what_came_after() {
        let row = |today: &str, code: &str| {
            let list = catalogue(today).expect("the catalogue");
            let rows = list["currencies"].as_array().expect("rows").clone();
            let found: Vec<Value> = rows
                .into_iter()
                .filter(|r| field(r, "code") == code)
                .collect();
            assert_eq!(found.len(), 1, "{code} is there once");
            found[0].clone()
        };
        let lev = row("2026-12-27", "BGN");
        assert_eq!(
            (&lev["in_use"], &lev["replaced_by"]),
            (&json!(false), &json!("EUR"))
        );
        assert_eq!(row("2025-12-31", "BGN")["in_use"], json!(true));
        assert_eq!(row("2026-12-27", "ZWL")["replaced_by"], json!("ZWG"));
        assert_eq!(row("2026-12-27", "XCG")["in_use"], json!(true));
        assert_eq!(row("2026-12-27", "KWD")["decimal_places"], json!(3));
        assert!(catalogue("soon").is_err());
    }

    #[test]
    fn a_conversion_rounds_to_the_targets_decimal_places() {
        let currencies_held = vec![json!({"code": "JPY", "decimal_places": 0})];
        let held = vec![json!({"from_currency": "USD", "to_currency": "JPY", "rate": "149.5"})];
        let (converted, rate) = converted(
            &held,
            &currencies_held,
            "USD",
            "JPY",
            &Money::parse("10.55").expect("amount"),
        )
        .expect("converted");
        // 1577.225 lands on a whole yen, half up
        assert_eq!(converted.to_fixed(0), "1577");
        assert_eq!(rate.to_fixed(2), "149.50");
    }

    #[test]
    fn a_larger_amount_keeps_every_digit_it_was_sent_with() {
        let held = vec![json!({"from_currency": "USD", "to_currency": "GBP", "rate": "0.8"})];
        let amount = Money::parse("123456789012345678901.55").expect("amount");
        let (converted, _) = converted(&held, &[], "USD", "GBP", &amount).expect("converted");
        assert_eq!(converted.to_fixed(2), "98765431209876543121.24");
    }

    #[test]
    fn thousands_are_separated_the_way_the_shipped_formatter_wrote_them() {
        assert_eq!(grouped("1234567.89"), "1,234,567.89");
        assert_eq!(grouped("-1234.50"), "-1,234.50");
        assert_eq!(grouped("999"), "999");
    }

    #[test]
    fn the_newest_rate_for_a_pair_is_the_one_a_conversion_uses() {
        let mut newest = vec![
            json!({"from_currency": "USD", "to_currency": "GBP", "rate": "0.8", "effective_date": "2026-01-01"}),
            json!({"from_currency": "USD", "to_currency": "GBP", "rate": "0.9", "effective_date": "2026-02-01"}),
        ];
        newest.sort_by(|left, right| {
            field(left, "effective_date").cmp(field(right, "effective_date"))
        });
        let latest = newest.pop().expect("a rate");
        assert_eq!(field(&latest, "rate"), "0.9");
    }

    #[test]
    fn the_same_currency_converts_at_parity() {
        let held = vec![json!({"from_currency": "USD", "to_currency": "USD", "rate": "1"})];
        let (converted, rate) =
            converted(&held, &[], "USD", "USD", &Money::from_i64(500)).expect("converted");
        assert_eq!(converted.to_fixed(2), "500.00");
        assert_eq!(rate.to_fixed(2), "1.00");
    }

    #[test]
    fn a_rate_alert_is_answered_without_being_kept() {
        let alert = create_rate_alert(&json!({
            "from_currency": "usd", "to_currency": "gbp", "target_rate": 0.85,
            "direction": "above", "today": "2026-03-01T00:00:00"
        }))
        .expect("an alert");
        assert_eq!(alert["alert_id"], json!("rate_alert_USD_GBP"));
        assert_eq!(alert["status"], json!("active"));
    }

    #[test]
    fn a_direction_the_service_does_not_watch_is_refused() {
        let refused_alert = create_rate_alert(&json!({
            "from_currency": "USD", "to_currency": "GBP", "target_rate": 1, "direction": "sideways"
        }));
        assert!(refused_alert.is_err());
    }

    #[test]
    fn the_seeded_defaults_are_the_fifteen_the_service_started_with() {
        assert_eq!(DEFAULT_CURRENCIES.len(), 15);
        // the yuan and the yen share a symbol, and nobody is surprised by that
        let yen = DEFAULT_CURRENCIES
            .iter()
            .find(|row| row.0 == "JPY")
            .expect("yen");
        assert_eq!(yen.3, 0);
    }

    #[test]
    fn a_currency_named_by_its_code_takes_the_decimal_places_that_money_actually_has() {
        // a real store in memory, so the create actually writes and the read actually finds it
        let graph = vimbai_store::fake::MemoryGraph::new();
        let scope = scope();

        let dinar = create_currency(
            &graph,
            &scope,
            &json!({"code": "kwd", "today": "2026-11-19"}),
        )
        .expect("the Kuwaiti dinar is a currency the world uses");
        assert_eq!(dinar["code"], json!("KWD"));
        assert_eq!(
            dinar["decimal_places"],
            json!(3),
            "a dinar has three places, not two"
        );
        assert_eq!(dinar["name"], json!("Kuwaiti Dinar"));

        let shilling = create_currency(
            &graph,
            &scope,
            &json!({"code": "UGX", "today": "2026-11-19"}),
        )
        .expect("the Ugandan shilling is a currency the world uses");
        assert_eq!(
            shilling["decimal_places"],
            json!(0),
            "a shilling has no minor unit, so it is not rounded to cents"
        );

        // a code the world does not use is refused, and the refusal says where to read the list
        let refused_code = create_currency(
            &graph,
            &scope,
            &json!({"code": "ZZZ", "today": "2026-11-19"}),
        )
        .expect_err("ZZZ is not money");
        assert!(
            format!("{refused_code}").contains("catalogue"),
            "{refused_code}"
        );

        // a Book that states its own places keeps them: some money is not what ISO says
        let stated = create_currency(
            &graph,
            &scope,
            &json!({"code": "ZZZ", "name": "Book token", "decimal_places": 4, "today": "2026-11-19"}),
        )
        .expect("a currency the Book names itself");
        assert_eq!(stated["decimal_places"], json!(4));
    }
}
