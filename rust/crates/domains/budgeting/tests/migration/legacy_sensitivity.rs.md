# Ownership

This file owns the legacy sensitivity verification fixture for Budgeting `tests/migration`. The planned target `tests/migration/legacy_sensitivity.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3499.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Preserve original inputs and historical associations. Cutover reconciles authority IDs and dated scope, not row count or aggregate value; missing authority, ambiguous amount or unknown currency blocks promotion, preserving prior access. Use an isolated scoped fixture for legacy sensitivity. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

A migration must preserve whether a shock is absolute or relative and any lost semantics as unresolved, not reapply a value under a default unit.

# Integration

```text
legacy and qualified original records
   ↓
legacy sensitivity
   ↓
migration and run authorization review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible legacy sensitivity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `MappingAmbiguous`, `LegacyValueUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `MappingEdition`, `SourceSnapshot`, `Amount`, `Currency`, `Period`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Import legacy sensitivity 2 with documented percentage-point basis and compare 10%→12%. Import a row whose basis is absent and keep original 2 and unqualified status rather than asserting 10.2% or 12%.

Shared acceptance context: Apply [K](../../BUDGETING-ACCEPTANCE-154.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
