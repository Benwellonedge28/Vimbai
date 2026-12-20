<!-- Legacy Forecasts evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy forecasts verification fixture for Budgeting `tests/migration`. The pinned owner design declares `tests/migration/legacy_forecasts.rs` at line 3497.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Preserve original inputs and historical associations. Cutover reconciles authority IDs and dated scope, not row count or aggregate value; missing authority, ambiguous amount or unknown currency blocks promotion, preserving prior access. Use an isolated scoped fixture for legacy forecasts. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

# Integration

~~~text
legacy and qualified original records
   ↓
Legacy Forecasts evidence boundary
   ↓
migration and run authorization review
~~~

# Scalability

No semantic limit is imposed on eligible legacy forecasts work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `MappingAmbiguous`, `LegacyValueUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `MappingEdition`, `SourceSnapshot`, `Amount`, `Currency`, `Period`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Two projections have equal amounts but one maps to the wrong Book. Refuse qualified cutover; leave legacy reads and approved writer intact. At the legacy forecasts boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Preserve original inputs and historical associations. Compare the independent source result, not an inferred write.
