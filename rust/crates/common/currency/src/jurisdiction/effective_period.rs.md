# jurisdiction/effective_period.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The one period is `definition/effective_period.rs`.

# Ownership

This file owns the effective period contract for Currency `jurisdiction`. The planned target `src/jurisdiction/effective_period.rs` appears in the [pinned master](../../CURRENCY-DESIGN.md) at pinned source line 431.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions.

# Invariants

A code match does not prove identity, tender status or availability. Preserve explicitly qualified custom currency codes; do not infer official classification or authority. For effective period, distinguish effective dates, publication time and knowledge cutoff. Preserve old records and link successor editions; never silently recompute a historic output.

Monetary jurisdiction assertions apply only through explicit effective intervals and versioned source evidence.

# Integration

```text
reviewed monetary identity and source edition
   ↓
effective period
   ↓
Common currency qualification and reference lookup
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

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

File-specific proposed acceptance (NotRun): For one fixture, query 31 March and 1 April around a version boundary while local token has same alias. Earlier relation must remain intact and later cannot fall back by alias where new relation missing.

Shared acceptance context: Apply [C01](../../CURRENCY-ACCEPTANCE-172.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
