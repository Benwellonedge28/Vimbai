<!-- Budgeting placeholder forecast detection contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the placeholder forecast detection contract for Budgeting `migration`. The planned target `src/migration/placeholder_forecast_detection.rs` appears in the pinned master at source line 2900.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Preserve original inputs and historical associations. Cutover reconciles authority IDs and dated scope, not row count or aggregate value; missing authority, ambiguous amount or unknown currency blocks promotion, preserving prior access. Label placeholder forecast detection as planned or derived; freeze inputs and approved method. Do not substitute estimated value for qualified actual or fabricate uncertainty.

# Integration

~~~text
legacy and qualified original records
   ↓
Budgeting placeholder forecast detection contract
   ↓
migration and run authorization review
~~~

# Scalability

No semantic limit is imposed on eligible placeholder forecast detection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `MappingAmbiguous`, `LegacyValueUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `MappingEdition`, `SourceSnapshot`, `Amount`, `Currency`, `Period`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two projections have equal amounts but one maps to the wrong Book. Refuse qualified cutover; leave legacy reads and approved writer intact. Separate synthetic fixture: For placeholder forecast detection, compare a qualified closed snapshot to the same amounts from a later edition containing pending evidence. The earlier edition cannot acquire later evidence or label it an actual.
