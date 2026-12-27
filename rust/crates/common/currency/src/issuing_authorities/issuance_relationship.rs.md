# issuing_authorities/issuance_relationship.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Which currency an issuer issues, for how long, and the source.

| Rule | Where it is tested |
| --- | --- |
| A currency nobody defined cannot have an issuer | The same check as `a_use_told_twice_or_of_an_unknown_currency_is_refused` in `registry/builder.rs`; no test of its own yet |

<!-- Currency issuance relationship contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the issuance relationship contract for Currency `issuing_authorities`. The planned target `src/issuing_authorities/issuance_relationship.rs` appears in the pinned master at source line 446.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For issuance relationship, preserve source and target identities and mapping edition. Exact, approximate, partial, ambiguous and unmapped results remain distinguishable.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Currency issuance relationship contract
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible issuance relationship work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. Verify the issuance relationship result tracks its own scoped evidence; an unavailable owner result stays unresolved.
