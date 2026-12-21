<!-- Budgeting scenario export contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the scenario export contract for Budgeting `exports`. The planned target `src/exports/scenario_export.rs` appears in the pinned master at source line 2870.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Preserve original inputs and historical associations. Cutover reconciles authority IDs and dated scope, not row count or aggregate value; missing authority, ambiguous amount or unknown currency blocks promotion, preserving prior access. Label scenario export as planned or derived; freeze inputs and approved method. Do not substitute estimated value for qualified actual or fabricate uncertainty.

# Integration

~~~text
legacy and qualified original records
   ↓
Budgeting scenario export contract
   ↓
migration and run authorization review
~~~

# Scalability

No semantic limit is imposed on eligible scenario export work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `MappingAmbiguous`, `LegacyValueUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `MappingEdition`, `SourceSnapshot`, `Amount`, `Currency`, `Period`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two projections have equal amounts but one maps to the wrong Book. Refuse qualified cutover; leave legacy reads and approved writer intact. Separate synthetic fixture: For scenario export, compare a qualified closed snapshot to the same amounts from a later edition containing pending evidence. The earlier edition cannot acquire later evidence or label it an actual.


## Placement boundary clarification (NotRun)

Scenario export retains scenario identity, assumptions edition and derivation status instead of implying adoption or commitment. This is an inert local design contract; no live data transfer, real disclosure, grant evaluation, owner mutation, or external action is specified by this clarification.

Historical named case: [K](../../BUDGETING-ACCEPTANCE-154.md#k) remains NotRun and is retained as complementary acceptance context.

Proposed local fixture (NotRun): Two fixture scenarios have equal projected totals but different assumptions editions; preserve both and emit no adopted budget or effect.
