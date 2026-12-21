# Ownership

This file owns the streaming ingestion contract for Reference Data `benches`. The planned target `benches/streaming_ingestion.rs` appears in the [pinned master](../REFERENCE-DATA-DESIGN.md) at pinned source line 2398.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Observability is not validation or disclosure permission. Use established verification interfaces and scoped synthetic tests; never report a skipped check as pass. Use isolated synthetic streaming ingestion fixtures and verify exact scoped outcomes plus absence of unauthorized writes; skipped checks are NotRun.

Record progress and result parity by exact chunk coverage before timing comparisons; interrupted or dropped chunks cannot count as faster completed ingestion.

# Integration

```text
sanitized dataset event and verified audience policy
   ↓
streaming ingestion
   ↓
authorized observers and synthetic validation
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible streaming ingestion work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `DisclosureDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `evidence_kind`, `scope_ref`, `fixture_revision`, `status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Ingest three synthetic chunks in registered order and compare complete rows against serial reference. Interrupt after two, retain coverage and exclude from complete-run measurement.

Original acceptance context: Apply [R07](../REFERENCE-DATA-ACCEPTANCE-170.md#r07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
