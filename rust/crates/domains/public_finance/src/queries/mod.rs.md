<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `allotment_query.rs`, `appropriation_authority_query.rs`, `borrowing_authority_query.rs`, `disclosure_query.rs`, `expenditure_authority_query.rs`, `fiscal_authority_query.rs`, `fiscal_position_query.rs`, `fiscal_risk_query.rs`, `historical_fiscal_query.rs`, `institution_query.rs`, `pagination.rs`, `programme_query.rs`, `public_revenue_query.rs`, `transfer_query.rs`, `warrant_query.rs`. The pinned owner design declares `src/queries/mod.rs` at line 3307.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Signals and suggestions never authorize operations. Query complete scope on a stable snapshot; distinguish incomplete, unverified, missing and zero. A moving forecast does not change a posted or previously published result. Expose these declared child interfaces: `allotment_query.rs`, `appropriation_authority_query.rs`, `borrowing_authority_query.rs`, `disclosure_query.rs`, `expenditure_authority_query.rs`, `fiscal_authority_query.rs`, `fiscal_position_query.rs`, `fiscal_risk_query.rs`, `historical_fiscal_query.rs`, `institution_query.rs`, `pagination.rs`, `programme_query.rs`, `public_revenue_query.rs`, `transfer_query.rs`, `warrant_query.rs`. Importing them does not grant fiscal authority or perform an effect. Expose each previously verified child interface only in its declared role: `allotment_query.rs`, `appropriation_authority_query.rs`, `borrowing_authority_query.rs`, `disclosure_query.rs`, `expenditure_authority_query.rs`, `fiscal_authority_query.rs`, `fiscal_position_query.rs`, `fiscal_risk_query.rs`, `historical_fiscal_query.rs`, `institution_query.rs`, `pagination.rs`, `programme_query.rs`, `public_revenue_query.rs`, `transfer_query.rs`, `warrant_query.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified appropriation and financial snapshots
   ↓
Src Queries module boundary
   ↓
read-only monitoring and decision review
~~~

# Scalability

No semantic limit is imposed on eligible queries module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `CoverageMissing`, `CursorMismatch`, `UnqualifiedSignal`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `MetricId`, `RuleVersion`, `Scope`, `SnapshotId`, `Cutoff`, `Cursor`, `Completeness`, `SignalStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Query 501 eligible records over multiple pages while new records arrive. Original snapshot gives 501 exactly; an interrupted query is incomplete, never a certified zero. In a synthetic composition fixture, import each previously qualified child (`allotment_query.rs`, `appropriation_authority_query.rs`, `borrowing_authority_query.rs`, `disclosure_query.rs`, `expenditure_authority_query.rs`, `fiscal_authority_query.rs`, `fiscal_position_query.rs`, `fiscal_risk_query.rs`, `historical_fiscal_query.rs`, `institution_query.rs`, `pagination.rs`, `programme_query.rs`, `public_revenue_query.rs`, `transfer_query.rs`, `warrant_query.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
