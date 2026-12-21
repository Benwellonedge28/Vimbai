# Ownership

This file owns the legacy scenarios verification fixture for Budgeting `tests/migration`. The planned target `tests/migration/legacy_scenarios.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3498.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Preserve original inputs and historical associations. Cutover reconciles authority IDs and dated scope, not row count or aggregate value; missing authority, ambiguous amount or unknown currency blocks promotion, preserving prior access. Use an isolated scoped fixture for legacy scenarios. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

Migrate scenario revisions and provenance, distinguishing unapproved legacy assumptions from verified actuals and preserving historical scenario output.

# Integration

```text
legacy and qualified original records
   ↓
legacy scenarios
   ↓
migration and run authorization review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible legacy scenarios work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `MappingAmbiguous`, `LegacyValueUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `MappingEdition`, `SourceSnapshot`, `Amount`, `Currency`, `Period`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Load legacy scenario S7 with USD90 estimate and unapproved assumption reference. Preserve estimate and source, mark it unqualified under current policy, and verify no monetary actual is created.

Shared acceptance context: Apply [K](../../BUDGETING-ACCEPTANCE-154.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
