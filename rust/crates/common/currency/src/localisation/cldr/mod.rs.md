# localisation/cldr/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. Unicode CLDR is not read. The names and signs are Vimbai's own table. Its licence allows use, so it may be added when more languages are needed.

<!-- Src Localisation Cldr interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `conformance.rs`, `mapping.rs`, `parser.rs`. The pinned owner design declares `src/localisation/cldr/mod.rs` at line 496.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Distinguish exact stored value, settlement quantum and display rounding. Unknown currency cannot inherit legacy display-only defaults on qualified writes. Expose only the applicable mapped interfaces: `conformance.rs`, `mapping.rs`, `parser.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `conformance.rs`, `mapping.rs`, `parser.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved currency metadata and exact amount
   ↓
Src Localisation Cldr interface composition
   ↓
Common Money and presentation consumers
~~~

# Scalability

No semantic limit is imposed on eligible localisation / cldr module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPrecision`, `UnknownCurrency`, `ImplicitRoundingDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `exact_decimal`, `display_profile`, `rounding_policy`, `precision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Keep 123.450001 exact in storage; a two-decimal view may show 123.45 but cannot rewrite posting input or approve settlement rounding. For this module, compare closure over `conformance.rs`, `mapping.rs`, `parser.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
