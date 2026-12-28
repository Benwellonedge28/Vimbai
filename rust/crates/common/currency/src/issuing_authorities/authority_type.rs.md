# issuing_authorities/authority_type.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Central bank, other public issuer, or private issuer. It says nothing about legal tender.

| Rule | Where it is tested |
| --- | --- |
| One name with two kinds is two issuers | `one_name_with_two_kinds_is_two_issuers` in `authority_reference.rs` |

<!-- Authority type scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the authority type contract for Currency `issuing_authorities`. The pinned owner design declares `src/issuing_authorities/authority_type.rs` at line 445.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For authority type, bind approved publisher or competent owner, scope, effective interval and evidence. Publication alone creates no legal, commercial or reporting permission.

# Integration

~~~text
reviewed monetary identity and source edition
   ↓
Authority type scoped evidence
   ↓
Common currency qualification and reference lookup
~~~

# Scalability

No semantic limit is imposed on eligible authority type work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyUnknown`, `IssuerUnverified`, `CodeAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `currency_id`, `code_namespace`, `issuer_ref`, `edition`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A public authority and private provider share a display name; the persisted classification differentiates them without inferring legal tender from a role label.
