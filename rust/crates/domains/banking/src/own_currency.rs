//! Money that a Book adds and no state issues: the money of a community, and what lives on a network.
//!
//! A request without `kind` is not this module's business. What it adds has an identity of its own, so a token called USD is never the
//! dollar, and no rate to any other money is assumed.

use std::num::NonZeroU32;

use serde_json::{json, Value};

use vimbai_currency::community::{community_currency, CommunityKind, CommunityReference};
use vimbai_currency::definition::CurrencyDefinition;
use vimbai_currency::digital::{
    digital_currency, native_currency, DigitalKind, NetworkReference, TokenReference,
};
use vimbai_currency::identity::CurrencyId;
use vimbai_currency::registry::bundled;
use vimbai_currency::CurrencyError;
use vimbai_store::read::{refused, text};
use vimbai_store::StoreError;

const KINDS: &str = "native, token, stablecoin, wrapped, local, complementary, mutual_credit, time_based, cooperative or private";

/// The record of the new money, or `None` when the request names no `kind`.
pub(crate) fn own_money(
    code: &str,
    name: &str,
    places: Option<i64>,
    payload: &Value,
) -> Result<Option<Value>, StoreError> {
    let kind = text(payload, "kind").trim().to_lowercase();
    if kind.is_empty() {
        return Ok(None);
    }
    match bundled().money(code) {
        Err(CurrencyError::UnknownCurrency(_)) => {}
        Err(error @ CurrencyError::InvalidIdentifier(_)) => return Err(said(error)),
        _ => {
            return Err(refused(&format!(
                "{code} is already the code of another money in the world's list. Give this one another code."
            )))
        }
    }
    let stated = Stated { code, name, places };
    let (definition, more) = match kind.as_str() {
        "native" | "token" | "stablecoin" | "wrapped" => digital(&kind, &stated, payload)?,
        _ => community(&kind, &stated, payload)?,
    };
    let mut record = json!({
        "code": definition.code.as_str(),
        "name": definition.name,
        "decimal_places": definition.places().map_err(said)?,
        "identity": definition.currency().to_string(),
        "kind": kind,
    });
    for (field, value) in more {
        record[field] = json!(value);
    }
    Ok(Some(record))
}

struct Stated<'a> {
    code: &'a str,
    name: &'a str,
    places: Option<i64>,
}

impl Stated<'_> {
    fn name_and_places(&self) -> Result<(&str, u8), StoreError> {
        let places = self.places.and_then(|places| u8::try_from(places).ok());
        match places {
            Some(places) if !self.name.trim().is_empty() => Ok((self.name, places)),
            _ => Err(refused(&format!(
                "Give {} a name and its decimal_places.",
                self.code
            ))),
        }
    }
}

type Added = (CurrencyDefinition, Vec<(&'static str, String)>);

fn digital(kind: &str, stated: &Stated<'_>, payload: &Value) -> Result<Added, StoreError> {
    let network = NetworkReference::read(&text(payload, "network"))
        .map_err(|_| refused("network has to name the network, such as bitcoin"))?;
    let mut more = vec![("network", network.to_string())];
    if kind == "native" {
        if let Some(known) = native_currency(&network) {
            let known = known.map_err(said)?;
            let places = known.places().map_err(said)?;
            if known.code.as_str() != stated.code || stated.places.is_some_and(|own| own != places)
            {
                return Err(refused(&format!(
                    "The money of {network} is {} with {places} decimal places.",
                    known.code
                )));
            }
            return Ok((known, more));
        }
        let (name, places) = stated.name_and_places()?;
        let made = digital_currency(&DigitalKind::Native(network), stated.code, name, places);
        return Ok((made.map_err(said)?, more));
    }
    let token = TokenReference::new(network, &text(payload, "contract"))
        .map_err(|_| refused("contract has to be the address of the contract on that network"))?;
    more.push(("contract", token.contract().to_owned()));
    let mut other = || -> Result<CurrencyId, StoreError> {
        let named = text(payload, "follows");
        let money = bundled().money(&named).map_err(|_| {
            refused("follows has to be the code of the money it is meant to keep pace with, such as USD")
        })?;
        more.push(("follows", money.code.to_string()));
        Ok(money.currency().clone())
    };
    let made = match kind {
        "stablecoin" => DigitalKind::Stablecoin {
            follows: other()?,
            token,
        },
        "wrapped" => DigitalKind::Wrapped {
            stands_for: other()?,
            token,
        },
        _ => DigitalKind::Token(token),
    };
    let (name, places) = stated.name_and_places()?;
    let definition = digital_currency(&made, stated.code, name, places).map_err(said)?;
    Ok((definition, more))
}

fn community(kind: &str, stated: &Stated<'_>, payload: &Value) -> Result<Added, StoreError> {
    let mut more = Vec::new();
    let kind = match kind {
        "local" => CommunityKind::Local,
        "complementary" => CommunityKind::Complementary,
        "mutual_credit" => CommunityKind::MutualCredit,
        "cooperative" => CommunityKind::Cooperative,
        "private" => CommunityKind::Private,
        "time_based" => {
            let said = match payload.get("minutes") {
                Some(Value::Number(count)) => count.to_string(),
                _ => text(payload, "minutes"),
            };
            let minutes: NonZeroU32 = said.trim().parse().map_err(|_| {
                refused(
                    "minutes has to say how many minutes of work one unit stands for, such as 60",
                )
            })?;
            CommunityKind::TimeBased { minutes }
        }
        _ => return Err(refused(&format!("kind has to be {KINDS}."))),
    };
    if let CommunityKind::TimeBased { minutes } = kind {
        more.push(("minutes", minutes.to_string()));
    }
    let community = CommunityReference::read(&text(payload, "community")).map_err(|_| {
        refused("community has to name the group that keeps this money, in letters without accents and digits")
    })?;
    more.push(("community", community.to_string()));
    let (name, places) = stated.name_and_places()?;
    let definition = community_currency(&community, stated.code, name, places).map_err(said)?;
    Ok((definition, more))
}

fn said(error: CurrencyError) -> StoreError {
    refused(&format!("This money cannot be added: {error}."))
}
