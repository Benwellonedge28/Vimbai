# registry/indexes/classification.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. The register has fewer than 200 currencies, and nothing looks one up this way often enough to need an index.

<!-- Currency classification; planned design only, no implementation claimed. -->

# Ownership

This file owns the classification contract for Currency `registry/indexes`. The planned target `src/registry/indexes/classification.rs` appears in the pinned master at source line 313.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions; no action dispatch, authority change, live mutation or financial effect.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For classification, preserve source and target identities and mapping edition. Exact, approximate, partial, ambiguous and unmapped results remain distinguishable.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Currency classification
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible classification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred. Separately verify this classification read model reports unavailable rather than making an unqualified owner result appear complete.
