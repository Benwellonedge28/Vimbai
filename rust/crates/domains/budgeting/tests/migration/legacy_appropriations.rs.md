# Ownership

This file owns the legacy appropriations verification fixture for Budgeting `tests/migration`. The planned target `tests/migration/legacy_appropriations.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3496.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Preserve original inputs and historical associations. Cutover reconciles authority IDs and dated scope, not row count or aggregate value; missing authority, ambiguous amount or unknown currency blocks promotion, preserving prior access. Use an isolated scoped fixture for legacy appropriations. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

Preserve original appropriation identifiers, historical approvals and amount/currency evidence; conversion is not authority to reactivate closed capacity.

# Integration

```text
legacy and qualified original records
   ↓
legacy appropriations
   ↓
migration and run authorization review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible legacy appropriations work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `MappingAmbiguous`, `LegacyValueUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `MappingEdition`, `SourceSnapshot`, `Amount`, `Currency`, `Period`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Migrate historical GBP15 appropriation A1 marked closed with its legacy approval reference. Lookup returns closure and source ID unchanged; new period capacity is unchanged and no active replacement created.

Shared acceptance context: Apply [K](../../BUDGETING-ACCEPTANCE-154.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
