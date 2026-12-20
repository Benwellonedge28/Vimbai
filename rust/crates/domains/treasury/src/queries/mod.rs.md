<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `cash_account_query.rs`, `cash_position_query.rs`, `debt_query.rs`, `exposure_query.rs`, `filters.rs`, `forecast_query.rs`, `funding_query.rs`, `historical_query.rs`, `liquidity_query.rs`, `pagination.rs`, `policy_query.rs`. The pinned owner design declares `src/queries/mod.rs` at line 1037.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Governed limits and reports apply to authorized evidence; keep observed, projected and received separate. Reviewed report or policy trigger does not execute external actions or establish conformance. Limit disclosure to current scope. Expose declared child interfaces: `cash_account_query.rs`, `cash_position_query.rs`, `debt_query.rs`, `exposure_query.rs`, `filters.rs`, `forecast_query.rs`, `funding_query.rs`, `historical_query.rs`, `liquidity_query.rs`, `pagination.rs`, `policy_query.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `cash_account_query.rs`, `cash_position_query.rs`, `debt_query.rs`, `exposure_query.rs`, `filters.rs`, `forecast_query.rs`, `funding_query.rs`, `historical_query.rs`, `liquidity_query.rs`, `pagination.rs`, `policy_query.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified operator policy, owner evidence and scoped snapshots
   ↓
Src Queries module boundary
   ↓
approved treasury control and reports
~~~

# Scalability

No semantic limit is imposed on eligible queries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PolicyUnqualified`, `CoverageMissing`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `Cutoff`, `Snapshot`, `AuthorityRef`, `Completeness`, `PublicationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity. In a synthetic composition fixture, import each previously qualified child (`cash_account_query.rs`, `cash_position_query.rs`, `debt_query.rs`, `exposure_query.rs`, `filters.rs`, `forecast_query.rs`, `funding_query.rs`, `historical_query.rs`, `liquidity_query.rs`, `pagination.rs`, `policy_query.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
