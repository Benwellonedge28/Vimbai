<!-- Public_Finance conflict of interest reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the conflict of interest reference contract for Public Finance `fiscal_integrity`. Planned target `src/fiscal_integrity/conflict_of_interest_reference.rs` appears in the pinned master at source line 2894. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Signals and suggestions never authorize operations. Query complete scope on a stable snapshot; distinguish incomplete, unverified, missing and zero. A moving forecast does not change a posted or previously published result. Use the versioned qualified conflict of interest reference; same names across institutions, periods or sources cannot imply equivalence or override historical interpretation.

# Integration

~~~text
qualified appropriation and financial snapshots
   ↓
Public_Finance conflict of interest reference contract
   ↓
read-only monitoring and decision review
~~~

# Scalability

No semantic limit is imposed on eligible conflict of interest reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `CoverageMissing`, `CursorMismatch`, `UnqualifiedSignal`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `MetricId`, `RuleVersion`, `Scope`, `SnapshotId`, `Cutoff`, `Cursor`, `Completeness`, `SignalStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Query 501 eligible records over multiple pages while new records arrive. Original snapshot gives 501 exactly; an interrupted query is incomplete, never a certified zero. Separate synthetic fixture: Reuse the display label of conflict of interest reference on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.
