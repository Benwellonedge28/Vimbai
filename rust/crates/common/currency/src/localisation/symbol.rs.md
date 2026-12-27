# localisation/symbol.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The signs written beside an amount. Each currency has one that tells it apart, such as `US$`, and a short one, such as `$`, that others may share.

| Rule | Where it is tested |
| --- | --- |
| A sign gives every currency written with it and chooses none. It is never read as a code | `a_dollar_sign_alone_does_not_say_which_dollar` |
| Two currencies in use together never have the same telling-apart sign, and a sign holds no figure | `a_symbol_stands_for_one_currency_and_a_language_has_one_name` in `registry/builder.rs` |

The table is Vimbai's own and has about seventy currencies. Unicode CLDR has not been used.

<!-- Currency symbol contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the symbol contract for Currency `localisation`. The planned target `src/localisation/symbol.rs` appears in the pinned master at source line 491.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Distinguish exact stored value, settlement quantum and display rounding. Unknown currency cannot inherit legacy display-only defaults on qualified writes. For symbol, bound the localisation record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
approved currency metadata and exact amount
   ↓
Currency symbol contract
   ↓
Common Money and presentation consumers
~~~

# Scalability

No semantic limit is imposed on eligible symbol work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPrecision`, `UnknownCurrency`, `ImplicitRoundingDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `exact_decimal`, `display_profile`, `rounding_policy`, `precision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Keep 123.450001 exact in storage; a two-decimal view may show 123.45 but cannot rewrite posting input or approve settlement rounding. Verify the symbol result tracks its own scoped evidence; an unavailable owner result stays unresolved.
