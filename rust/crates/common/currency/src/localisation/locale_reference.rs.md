# localisation/locale_reference.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A language, such as `fr`, or the language of one country, such as `fr-CA`.

| Rule | Where it is tested |
| --- | --- |
| It is read however it is written, and anything else is refused | `a_language_is_read_however_it_is_written` |

<!-- Currency locale reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the locale reference contract for Currency `localisation`. The planned target `src/localisation/locale_reference.rs` appears in the pinned master at source line 486.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Distinguish exact stored value, settlement quantum and display rounding. Unknown currency cannot inherit legacy display-only defaults on qualified writes. For locale reference, bound the localisation record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
approved currency metadata and exact amount
   ↓
Currency locale reference contract
   ↓
Common Money and presentation consumers
~~~

# Scalability

No semantic limit is imposed on eligible locale reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPrecision`, `UnknownCurrency`, `ImplicitRoundingDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `exact_decimal`, `display_profile`, `rounding_policy`, `precision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Keep 123.450001 exact in storage; a two-decimal view may show 123.45 but cannot rewrite posting input or approve settlement rounding. Verify the locale reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
