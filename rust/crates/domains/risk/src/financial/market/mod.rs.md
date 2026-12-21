# Ownership

This file owns the financial / market module surface contract for Risk `financial/market`. The planned target `src/financial/market/mod.rs` appears in the [pinned master](../../../RISK-DESIGN.md) at source line 415.

Exact repository placement verified against pinned master line 415; planned design only, not implementation evidence.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. Expose the mapped local interfaces: `basis_risk.rs`, `commodity_risk.rs`, `credit_spread_risk.rs`, `currency_risk.rs`, `drawdown_result.rs`, `equity_risk.rs`, `expected_shortfall_result.rs`, `inflation_risk.rs`, `interest_rate_risk.rs`, `market_exposure.rs`, `market_factor.rs`, `market_risk_monitoring.rs`, `sensitivity_result.rs`, `value_at_risk_result.rs`, `volatility_risk.rs`. Importing the module commits nothing and changes no authority.

Reconciliation rule: Keep each market exposure and calculated-result descriptor separately attributable to source, horizon, currency and model edition; no financial effect or investment advice follows. Exact direct descriptors: basis_risk.rs, commodity_risk.rs, credit_spread_risk.rs, currency_risk.rs, drawdown_result.rs, equity_risk.rs, expected_shortfall_result.rs, inflation_risk.rs, interest_rate_risk.rs, market_exposure.rs, market_factor.rs, market_risk_monitoring.rs, sensitivity_result.rs, value_at_risk_result.rs, volatility_risk.rs.

# Integration

```text
qualified input snapshot and reviewed assumptions
   ↓
financial / market module surface
   ↓
risk estimates and financial owner review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible financial / market module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two historical observed result references carry identical amounts but different horizons; a combined readback preserves separate records and refuses direct comparison.

Apply [R02](../../../RISK-ACCEPTANCE-171.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
