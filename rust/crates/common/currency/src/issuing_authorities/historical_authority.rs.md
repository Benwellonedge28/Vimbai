# issuing_authorities/historical_authority.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. An issuer of former money is an `Issuance` with a last day, in `issuing_authorities/issuance_relationship.rs`.

<!-- Historical authority scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical authority contract for Currency `issuing_authorities`. The pinned owner design declares `src/issuing_authorities/historical_authority.rs` at line 451.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For historical authority, bind approved publisher or competent owner, scope, effective interval and evidence. Publication alone creates no legal, commercial or reporting permission.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Historical authority scoped evidence
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible historical authority work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A currency's issuer record changes at date D. Query D minus one returns the historical issuer, not today's name, while missing mapping remains unresolved.
