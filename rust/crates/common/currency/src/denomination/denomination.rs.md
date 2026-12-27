# denomination/denomination.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

One note or coin: its currency, kind, value, series, the days it is accepted, the last day it was issued, and the source.

| Rule | Where it is tested |
| --- | --- |
| A value of nothing or less, or the same note told twice, is refused | `a_note_worth_nothing_or_told_twice_is_refused` in `registry/builder.rs` |
| Every value can be paid in the currency | `every_note_and_coin_can_be_paid_in_its_currency` in `catalogue.rs` |

It holds no counts and no balances.

<!-- Currency denomination contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the denomination contract for Currency `denomination`. The planned target `src/denomination/denomination.rs` appears in the pinned master at source line 370.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Distinguish exact stored value, settlement quantum and display rounding. Unknown currency cannot inherit legacy display-only defaults on qualified writes. For denomination, carry declared exact value, typed units, effective basis and source reference. A missing rate, unsupported precision or display rounding cannot become a canonical amount.

# Integration

~~~text
approved currency metadata and exact amount
   ↓
Currency denomination contract
   ↓
Common Money and presentation consumers
~~~

# Scalability

No semantic limit is imposed on eligible denomination work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPrecision`, `UnknownCurrency`, `ImplicitRoundingDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `exact_decimal`, `display_profile`, `rounding_policy`, `precision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Keep 123.450001 exact in storage; a two-decimal view may show 123.45 but cannot rewrite posting input or approve settlement rounding. Verify the denomination result tracks its own scoped evidence; an unavailable owner result stays unresolved.
