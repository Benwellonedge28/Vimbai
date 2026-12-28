# denomination/issue_series.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Vimbai's own table of notes and coins, for the money of Zimbabwe, South Africa, Botswana, Zambia, the United States, the euro area and the United Kingdom. The others have none on record.

| Rule | Where it is tested |
| --- | --- |
| A series has its own days, as the kwacha notes of 2012 and of 2025 | `the_notes_and_coins_are_those_of_the_day` in `catalogue.rs` |

The notes of 100 and 200 Zimbabwe Gold are not in the table: they were announced, and no source seen on 2026-12-27 says that they were issued.

<!-- Currency issue series contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the issue series contract for Currency `denomination`. The planned target `src/denomination/issue_series.rs` appears in the pinned master at source line 377.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Distinguish exact stored value, settlement quantum and display rounding. Unknown currency cannot inherit legacy display-only defaults on qualified writes. For issue series, bound the denomination record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
approved currency metadata and exact amount
   ↓
Currency issue series contract
   ↓
Common Money and presentation consumers
~~~

# Scalability

No semantic limit is imposed on eligible issue series work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPrecision`, `UnknownCurrency`, `ImplicitRoundingDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `exact_decimal`, `display_profile`, `rounding_policy`, `precision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Keep 123.450001 exact in storage; a two-decimal view may show 123.45 but cannot rewrite posting input or approve settlement rounding. Verify the issue series result tracks its own scoped evidence; an unavailable owner result stays unresolved.
