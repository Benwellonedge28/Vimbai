# definition/effective_period.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The first and the last day a currency was used, both included. Either may be unrecorded.

| Rule | Where it is tested |
| --- | --- |
| Both ends are days of use, and the last does not come before the first | `both_ends_are_days_of_use` |
| An unrecorded end may meet anything | `an_end_that_is_not_known_may_meet_anything` |
| Two periods share the days from the later start to the earlier end | `two_periods_share_the_days_between_the_later_start_and_the_earlier_end` |

<!-- Currency effective period contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the effective period contract for Currency `definition`. The planned target `src/definition/effective_period.rs` appears in the pinned master at source line 266.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For effective period, distinguish effective dates, publication time and knowledge cutoff. Preserve old records and link successor editions; never silently recompute a historic output.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Currency effective period contract
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible effective period work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. Verify the effective period result tracks its own scoped evidence; an unavailable owner result stays unresolved.
