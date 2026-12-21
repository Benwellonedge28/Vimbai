<!-- Budgeting budget export request contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the budget export request contract for Budgeting `exports`. The planned target `src/exports/budget_export_request.rs` appears in the pinned master at source line 2865.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Preserve original inputs and historical associations. Cutover reconciles authority IDs and dated scope, not row count or aggregate value; missing authority, ambiguous amount or unknown currency blocks promotion, preserving prior access. Keep budget export request attached to the named imports record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
legacy and qualified original records
   ↓
Budgeting budget export request contract
   ↓
migration and run authorization review
~~~

# Scalability

No semantic limit is imposed on eligible budget export request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `MappingAmbiguous`, `LegacyValueUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `MappingEdition`, `SourceSnapshot`, `Amount`, `Currency`, `Period`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two projections have equal amounts but one maps to the wrong Book. Refuse qualified cutover; leave legacy reads and approved writer intact. Separate synthetic fixture: Start a pinned budget export request read, then revoke the synthetic Book grant before the next page. Subsequent output contains no protected values and is not labelled complete.


## Placement boundary clarification (NotRun)

The export request is a description of the requested scope, revision and format, not evidence that an export occurred, was delivered or approved. This is an inert local design contract; no live data transfer, real disclosure, grant evaluation, owner mutation, or external action is specified by this clarification.

Historical named case: [K](../../BUDGETING-ACCEPTANCE-154.md#k) remains NotRun and is retained as complementary acceptance context.

Proposed local fixture (NotRun): An inert request names edition 7 and no artifact exists; preserve Requested separately from Available and produce no outbound transfer.
