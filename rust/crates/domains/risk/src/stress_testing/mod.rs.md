# Ownership

This file owns the stress testing module surface contract for Risk `stress_testing`. The planned target `src/stress_testing/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 753.

Exact planned location: [pinned master](../../RISK-DESIGN.md) line 753; design only, not implementation or execution evidence.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. Expose the mapped local interfaces: `actuarial_stress.rs`, `climate_stress.rs`, `credit_stress.rs`, `liquidity_stress.rs`, `market_stress.rs`, `operational_stress.rs`, `reverse_stress.rs`, `sensitivity_test.rs`, `stress_factor.rs`, `stress_test_comparison.rs`, `stress_test_request.rs`, `stress_test_result.rs`, `stress_test_scope.rs`, `systemic_stress.rs`. Importing the module commits nothing and changes no authority.

Reconciliation rule: Stress result metadata binds scenario edition and supplied model evidence; simulated output is not an observed loss. Exact direct child contracts: `actuarial_stress.rs`, `climate_stress.rs`, `credit_stress.rs`, `liquidity_stress.rs`, `market_stress.rs`, `operational_stress.rs`, `reverse_stress.rs`, `sensitivity_test.rs`, `stress_factor.rs`, `stress_test_comparison.rs`, `stress_test_request.rs`, `stress_test_result.rs`, `stress_test_scope.rs`, `systemic_stress.rs`.

# Integration

```text
qualified input snapshot and reviewed assumptions
   ↓
stress testing module surface
   ↓
risk estimates and financial owner review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible stress testing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Scenario S1 emits a simulated result with no actual observation; show simulated only, no realized result.

Apply [R02](../../RISK-ACCEPTANCE-171.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
