# jurisdiction/jurisdiction_reference.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A country or territory, by the two letters of ISO 3166. It points at a place and decides nothing about it.

| Rule | Where it is tested |
| --- | --- |
| Two letters, or it is refused; a place that is not known here has no name | `a_place_is_two_letters_and_a_place_nobody_named_has_no_name` |

The English names are in `areas.rs` until the specialist for jurisdictions is built.

<!-- Currency jurisdiction reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the jurisdiction reference contract for Currency `jurisdiction`. The planned target `src/jurisdiction/jurisdiction_reference.rs` appears in the pinned master at source line 424.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For jurisdiction reference, bind approved publisher or competent owner, scope, effective interval and evidence. Publication alone creates no legal, commercial or reporting permission.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Currency jurisdiction reference contract
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible jurisdiction reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. Verify the jurisdiction reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
