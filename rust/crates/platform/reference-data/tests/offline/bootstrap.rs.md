# Ownership

This file owns the bootstrap verification fixture for Reference Data `tests/offline`. The planned target `tests/offline/bootstrap.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at pinned source line 2335.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Observability is not validation or disclosure permission. Use established verification interfaces and scoped synthetic tests; never report a skipped check as pass. Use isolated synthetic bootstrap fixtures and verify exact scoped outcomes plus absence of unauthorized writes; skipped checks are NotRun.

Offline bootstrap fixture requires complete declared dependencies and owner-scoped approval, retaining old writer until qualified activation.

# Integration

```text
sanitized dataset event and verified audience policy
   ↓
bootstrap
   ↓
authorized observers and synthetic validation
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible bootstrap work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `DisclosureDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `evidence_kind`, `scope_ref`, `fixture_revision`, `status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Load synthetic offline package R2 whose J2 dependency is missing; report staged incomplete and preserve R1. Add the verified J2 fixture to qualify only the documented next stage.

Original acceptance context: Apply [R07](../../REFERENCE-DATA-ACCEPTANCE-170.md#r07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
