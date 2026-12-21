# Ownership

This file owns the package verification contract for Reference Data `benches`. The planned target `benches/package_verification.rs` appears in the [pinned master](../REFERENCE-DATA-DESIGN.md) at source line 2402.

Exact repository placement verified against pinned master line 2402; planned design only, not implementation evidence.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Observability is not validation or disclosure permission. Use established verification interfaces and scoped synthetic tests; never report a skipped check as pass. Use isolated synthetic package verification fixtures and verify exact scoped outcomes plus absence of unauthorized writes; skipped checks are NotRun.

Reconciliation rule: Measure synthetic package verification separately from semantic acceptance; incomplete provenance or a skipped check cannot become a qualifying benchmark pass.

# Integration

```text
sanitized dataset event and verified audience policy
   ↓
package verification
   ↓
authorized observers and synthetic validation
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible package verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceIncomplete`, `DisclosureDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `evidence_kind`, `scope_ref`, `fixture_revision`, `status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two inert synthetic stationery-unit packages, one missing owner reference, have matching row counts; record the latter incomplete without publishing either package and without exposing raw private fields.

Apply [R07](../REFERENCE-DATA-ACCEPTANCE-170.md#r07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
