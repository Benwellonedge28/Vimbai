//! Address restrictions for the existing and strict simulation vocabularies.

use std::net::IpAddr;

use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use crate::policies::validation::words;

pub(in crate::evaluation) fn validate_supplied_address(payload: &Value) -> Result<(), StoreError> {
    if let Some(ip) = payload.get("source_ip") {
        if ip.as_str().is_none_or(|ip| ip.parse::<IpAddr>().is_err()) {
            return Err(refused("invalid simulation source address"));
        }
    }
    Ok(())
}

pub(super) fn allows(policy: &Value, source: &str, strict: bool) -> Result<bool, StoreError> {
    let listed = words(policy, "ip_whitelist");
    if !strict {
        return Ok(listed.is_empty() || listed.iter().any(|address| address.as_str() == source));
    }
    let addresses = listed
        .iter()
        .map(|ip| ip.parse::<IpAddr>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| refused("invalid policy address restriction"))?;
    Ok(addresses.is_empty()
        || source
            .parse::<IpAddr>()
            .is_ok_and(|ip| addresses.contains(&ip)))
}

pub(in crate::evaluation) fn allows_verified_address(
    listed: &std::collections::BTreeSet<IpAddr>,
    context: &crate::context::builder::SecurityContext,
) -> bool {
    listed.is_empty()
        || context
            .network()
            .is_some_and(|network| listed.contains(&network.address()))
}
