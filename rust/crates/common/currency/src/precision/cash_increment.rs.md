# precision/cash_increment.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The step a total is rounded to when it is paid in cash, place by place.

| Rule | Where it is tested |
| --- | --- |
| A place without a recorded step has none, and nothing is rounded there. A step counts from its own day | `cash_is_rounded_where_a_place_does_so_and_nowhere_else` |
| A place has one step at a time, and a step is more than nothing | `a_place_has_one_cash_step_at_a_time` in `registry/builder.rs` |

The catalogue tells the step, and `rust/crates/domains/accounting/src/cash_rounding.rs` checks a rounded cash payment against it. The table covers 13 places; those of
Canada, Australia, Hungary, Finland and Belgium were checked against public sources on 2026-12-27, the others were not.

<!-- Currency cash increment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the cash increment contract for Currency `precision`. The planned target `src/precision/cash_increment.rs` appears in the pinned master at source line 364.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Distinguish exact stored value, settlement quantum and display rounding. Unknown currency cannot inherit legacy display-only defaults on qualified writes. For cash increment, bound the precision record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
approved currency metadata and exact amount
   ↓
Currency cash increment contract
   ↓
Common Money and presentation consumers
~~~

# Scalability

No semantic limit is imposed on eligible cash increment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPrecision`, `UnknownCurrency`, `ImplicitRoundingDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `exact_decimal`, `display_profile`, `rounding_policy`, `precision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Keep 123.450001 exact in storage; a two-decimal view may show 123.45 but cannot rewrite posting input or approve settlement rounding. Verify the cash increment result tracks its own scoped evidence; an unavailable owner result stays unresolved.
