# Ownership

This file owns the financial / investment module surface contract for Risk `financial/investment`. The planned target `src/financial/investment/mod.rs` appears in the [pinned master](../../../RISK-DESIGN.md) at source line 466.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. Expose the mapped local interfaces: `concentration_risk.rs`, `diversification_result.rs`, `downside_risk_result.rs`, `idiosyncratic_risk.rs`, `investment_risk_monitoring.rs`, `portfolio_exposure.rs`, `portfolio_reference.rs`, `risk_adjusted_return_reference.rs`, `systematic_risk.rs`, `tracking_error_result.rs`. Importing the module commits nothing and changes no authority.

Investment risk output distinguishes observed positions, supplied return estimates and benchmark references.

# Integration

```text
qualified input snapshot and reviewed assumptions
   ↓
financial / investment module surface
   ↓
risk estimates and financial owner review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible financial / investment module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A projected return of 2 and observed return of 1 use distinct measure kinds; no transaction or recommendation is issued.

Apply [R02](../../../RISK-ACCEPTANCE-171.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
