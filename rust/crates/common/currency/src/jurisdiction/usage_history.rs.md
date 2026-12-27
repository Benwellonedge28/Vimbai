# jurisdiction/usage_history.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Every recorded use of a currency: those of a place itself and those that follow from a monetary union.

| Rule | Where it is tested |
| --- | --- |
| A use may be interrupted: the dollar in Zimbabwe from 2009 to June 2019, and again from March 2020 | `the_dollar_in_zimbabwe_was_interrupted` |
| Every ordinary money in use has at least one place | `every_ordinary_money_in_use_is_used_somewhere` |
| A use never lasts longer than the currency | `a_place_keeps_the_money_of_its_day` in `official_currency.rs` |

<!-- Currency usage history contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the usage history contract for Currency `jurisdiction`. The planned target `src/jurisdiction/usage_history.rs` appears in the pinned master at source line 432.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For usage history, distinguish effective dates, publication time and knowledge cutoff. Preserve old records and link successor editions; never silently recompute a historic output.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Currency usage history contract
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible usage history work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. Verify the usage history result tracks its own scoped evidence; an unavailable owner result stays unresolved.
