# precision/minor_units.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

How a currency is divided: so many decimal places, not applicable, or unknown. It also says whether an amount can be paid at all.

| Rule | Where it is tested |
| --- | --- |
| 100.50 yen cannot be paid, and 1.234 dinars can | `a_part_smaller_than_the_smallest_unit_cannot_be_paid` |
| Every digit of a long amount counts | `a_part_smaller_than_the_smallest_unit_cannot_be_paid` |
| Unknown is never read as two | `not_knowing_is_not_two_places` |
| A currency may be divided in parts that are not decimal, such as 240 pence. It then has no number of decimal places | `a_pound_of_240_pence_is_not_a_pound_of_100` |

Currencies divided in another way than by ten are not built.

<!-- Currency minor units contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the minor units contract for Currency `precision`. The planned target `src/precision/minor_units.rs` appears in the pinned master at source line 357.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Distinguish exact stored value, settlement quantum and display rounding. Unknown currency cannot inherit legacy display-only defaults on qualified writes. For minor units, carry declared exact value, typed units, effective basis and source reference. A missing rate, unsupported precision or display rounding cannot become a canonical amount.

# Integration

~~~text
approved currency metadata and exact amount
   ↓
Currency minor units contract
   ↓
Common Money and presentation consumers
~~~

# Scalability

No semantic limit is imposed on eligible minor units work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPrecision`, `UnknownCurrency`, `ImplicitRoundingDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `exact_decimal`, `display_profile`, `rounding_policy`, `precision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Keep 123.450001 exact in storage; a two-decimal view may show 123.45 but cannot rewrite posting input or approve settlement rounding. Verify the minor units result tracks its own scoped evidence; an unavailable owner result stays unresolved.
