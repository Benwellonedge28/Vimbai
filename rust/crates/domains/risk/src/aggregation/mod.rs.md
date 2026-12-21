# Ownership

This file owns the aggregation module surface contract for Risk `aggregation`. The planned target `src/aggregation/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 725.

Exact planned location: [pinned master](../../RISK-DESIGN.md) line 725; design only, not implementation or execution evidence.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. Expose the mapped local interfaces: `aggregation_basis.rs`, `aggregation_reconciliation.rs`, `aggregation_request.rs`, `aggregation_scope.rs`, `correlation_reference.rs`, `diversification_reference.rs`, `enterprise_risk_result.rs`, `exposure_deduplication.rs`, `group_risk_result.rs`, `portfolio_risk_result.rs`, `risk_dependency_reference.rs`. Importing the module commits nothing and changes no authority.

Reconciliation rule: Aggregate exposure metadata preserves source coverage, currency and cut; equal totals from different cuts are not comparable evidence. Exact direct child contracts: `aggregation_basis.rs`, `aggregation_reconciliation.rs`, `aggregation_request.rs`, `aggregation_scope.rs`, `correlation_reference.rs`, `diversification_reference.rs`, `enterprise_risk_result.rs`, `exposure_deduplication.rs`, `group_risk_result.rs`, `portfolio_risk_result.rs`, `risk_dependency_reference.rs`.

# Integration

```text
qualified input snapshot and reviewed assumptions
   ↓
aggregation module surface
   ↓
risk estimates and financial owner review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible aggregation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic totals 40 from cut A and B refer to different underlying IDs; projection flags coverage difference, not identical evidence.

Apply [R02](../../RISK-ACCEPTANCE-171.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
