//! The resolution itself. An account the caller named is checked and used or refused, and never replaced by another when it fails.
//! With no account named, the purpose is answered by the chart's role; a roleless chart is read by name only when the policy allows
//! it. Everything is read from one pinned chart.

use serde_json::Value;

use crate::account_resolution::ambiguity;
use crate::account_resolution::candidates::Candidate;
use crate::account_resolution::eligibility::check;
use crate::account_resolution::missing_account::not_found;
use crate::account_resolution::request::{ChartSnapshot, ResolutionRequest, Selector};
use crate::account_resolution::resolution_evidence::{edition_of, ResolutionEvidence};
use crate::account_resolution::resolution_policy::ResolutionPolicy;
use crate::account_resolution::result::Resolution;
use crate::account_resolution::role_reference::RoleAssignment;

fn text(account: &Value, key: &str) -> String {
    account
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_owned()
}

fn name_of(account: &Value) -> String {
    let named = text(account, "account_name");
    if named.is_empty() {
        text(account, "name")
    } else {
        named
    }
}

fn evidence(
    chart: &ChartSnapshot,
    account: &Value,
    purpose: &str,
    reason: &str,
) -> ResolutionEvidence {
    ResolutionEvidence {
        account: text(account, "account_number"),
        record_edition: edition_of(account),
        purpose: purpose.to_owned(),
        chart_edition: chart.edition,
        reason: reason.to_owned(),
    }
}

pub fn resolve(chart: &ChartSnapshot, request: &ResolutionRequest) -> Resolution {
    resolve_under(chart, request, &ResolutionPolicy::default())
}

pub fn resolve_under(
    chart: &ChartSnapshot,
    request: &ResolutionRequest,
    policy: &ResolutionPolicy,
) -> Resolution {
    let day = request.effective.as_deref();
    match &request.selector {
        Selector::Explicit(number) => {
            let Some(account) = chart
                .accounts
                .iter()
                .find(|account| text(account, "account_number") == *number)
            else {
                return not_found(chart, number);
            };
            match check(account, &request.kind, day) {
                Ok(()) => Resolution::Qualified {
                    number: number.clone(),
                    evidence: evidence(chart, account, "", "named"),
                },
                Err(why) => Resolution::Ineligible {
                    number: number.clone(),
                    why,
                },
            }
        }
        Selector::Purpose(purpose) => {
            let held: Vec<&Value> = chart
                .accounts
                .iter()
                .filter(|account| {
                    RoleAssignment::of(account, chart.edition)
                        .is_some_and(|role| role.role == purpose.id && role.holds_on(day))
                })
                .filter(|account| {
                    request.kind.is_empty() || text(account, "account_type") == request.kind
                })
                .collect();
            let found: Vec<Candidate> = held
                .iter()
                .map(|account| Candidate {
                    number: text(account, "account_number"),
                    name: name_of(account),
                    reason: format!("carries the role {}", purpose.id),
                })
                .collect();
            if let Some(ambiguous) = ambiguity::settle(found) {
                return ambiguous;
            }
            if let Some(account) = held.first() {
                let number = text(account, "account_number");
                return match check(account, &request.kind, day) {
                    Ok(()) => Resolution::Qualified {
                        number,
                        evidence: evidence(chart, account, &purpose.id, "role"),
                    },
                    Err(why) => Resolution::Ineligible { number, why },
                };
            }
            if policy.legacy_names {
                let words = purpose.id.replace('_', " ");
                let by_words = legacy(chart, &words, &request.kind, &purpose.id);
                if by_words.account().is_some() {
                    return by_words;
                }
                // the element the purpose belongs to: `depreciation_expense` finds the account an older chart calls Depreciation
                let element = words.split(' ').next().unwrap_or(&words).to_owned();
                if element != words {
                    let by_element = legacy(chart, &element, &request.kind, &purpose.id);
                    if by_element.account().is_some() {
                        return by_element;
                    }
                }
            }
            not_found(chart, &purpose.id)
        }
        Selector::LegacyName(words) => {
            if !policy.legacy_names {
                return not_found(chart, words);
            }
            match legacy_candidates(chart, words, &request.kind).as_slice() {
                [] => not_found(chart, words),
                _ => legacy(chart, words, &request.kind, ""),
            }
        }
    }
}

fn legacy_candidates<'a>(chart: &'a ChartSnapshot, words: &str, kind: &str) -> Vec<&'a Value> {
    chart
        .accounts
        .iter()
        .filter(|account| kind.is_empty() || text(account, "account_type") == kind)
        .filter(|account| text(account, "role").is_empty())
        .filter(|account| name_of(account).to_lowercase().contains(words))
        .collect()
}

/// The compatibility path: a roleless account whose name holds the words. For a purpose the first by chart order answers, as it
/// always has for an older Book; for words a person typed, two matches are a question.
fn legacy(chart: &ChartSnapshot, words: &str, kind: &str, purpose: &str) -> Resolution {
    let found = legacy_candidates(chart, words, kind);
    if purpose.is_empty() {
        let candidates = found
            .iter()
            .map(|account| Candidate {
                number: text(account, "account_number"),
                name: name_of(account),
                reason: format!("named like \"{words}\""),
            })
            .collect();
        if let Some(ambiguous) = ambiguity::settle(candidates) {
            return ambiguous;
        }
    }
    match found.first() {
        Some(account) => Resolution::Compatibility {
            number: text(account, "account_number"),
            evidence: evidence(chart, account, purpose, "roleless name"),
        },
        None => not_found(chart, words),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn chart() -> ChartSnapshot {
        ChartSnapshot::complete(
            1,
            vec![
                json!({"account_number": "4000", "name": "Turnover", "account_type": "revenue", "role": "sales"}),
                json!({"account_number": "6200", "name": "Depreciation", "account_type": "expense"}),
                json!({"account_number": "6100", "name": "Rent", "account_type": "expense", "closed_on": "2026-06-30"}),
            ],
        )
    }

    #[test]
    fn a_named_account_that_fails_is_never_replaced() {
        let closed = resolve(
            &chart(),
            &ResolutionRequest::explicit("6100", "expense").on("2026-07-01"),
        );
        assert!(matches!(closed, Resolution::Ineligible { ref number, .. } if number == "6100"));
        assert!(matches!(
            resolve(&chart(), &ResolutionRequest::explicit("9999", "")),
            Resolution::Missing(_)
        ));
    }

    #[test]
    fn a_purpose_is_found_by_role_and_an_older_chart_by_name() {
        assert_eq!(
            resolve(&chart(), &ResolutionRequest::purpose("sales", "revenue")).account(),
            Some("4000")
        );
        let older = resolve(
            &chart(),
            &ResolutionRequest::purpose("depreciation_expense", "expense"),
        );
        assert!(matches!(older, Resolution::Compatibility { ref number, .. } if number == "6200"));
        let roles_only = resolve_under(
            &chart(),
            &ResolutionRequest::purpose("depreciation_expense", "expense"),
            &ResolutionPolicy::roles_only(),
        );
        assert!(matches!(roles_only, Resolution::Missing(_)));
    }
}
