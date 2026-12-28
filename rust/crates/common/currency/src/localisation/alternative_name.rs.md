# localisation/alternative_name.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Other names people use, such as "Renminbi". They help to find a currency and are never its name of record.

| Rule | Where it is tested |
| --- | --- |
| A currency is found by them | `a_search_gives_all_that_fit_and_chooses_none` in `discovery/search.rs` |

<!-- Currency alternative name contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the alternative name contract for Currency `localisation`. The planned target `src/localisation/alternative_name.rs` appears in the pinned master at source line 489.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Distinguish exact stored value, settlement quantum and display rounding. Unknown currency cannot inherit legacy display-only defaults on qualified writes. For alternative name, bound the localisation record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
approved currency metadata and exact amount
   ↓
Currency alternative name contract
   ↓
Common Money and presentation consumers
~~~

# Scalability

No semantic limit is imposed on eligible alternative name work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPrecision`, `UnknownCurrency`, `ImplicitRoundingDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `exact_decimal`, `display_profile`, `rounding_policy`, `precision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Keep 123.450001 exact in storage; a two-decimal view may show 123.45 but cannot rewrite posting input or approve settlement rounding. Verify the alternative name result tracks its own scoped evidence; an unavailable owner result stays unresolved.
