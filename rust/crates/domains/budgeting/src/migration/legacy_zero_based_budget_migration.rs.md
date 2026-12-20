<!-- Budgeting legacy zero based budget migration contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy zero based budget migration contract for Budgeting `migration`. The planned target `src/migration/legacy_zero_based_budget_migration.rs` appears in the pinned master at source line 2892.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Preserve original inputs and historical associations. Cutover reconciles authority IDs and dated scope, not row count or aggregate value; missing authority, ambiguous amount or unknown currency blocks promotion, preserving prior access. Legacy zero based budget migration preserves units, exact amount and qualified rule. Missing or mismatched basis and zero denominator are explicit typed outcomes.

# Integration

~~~text
legacy and qualified original records
   ↓
Budgeting legacy zero based budget migration contract
   ↓
migration and run authorization review
~~~

# Scalability

No semantic limit is imposed on eligible legacy zero based budget migration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `MappingAmbiguous`, `LegacyValueUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `MappingEdition`, `SourceSnapshot`, `Amount`, `Currency`, `Period`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two projections have equal amounts but one maps to the wrong Book. Refuse qualified cutover; leave legacy reads and approved writer intact. Separate synthetic fixture: Replay the same authorised legacy zero based budget migration input after an interrupted response and retain the original result if complete. A reused operation ID tied to a changed scope/revision must not overwrite the preceding result.
