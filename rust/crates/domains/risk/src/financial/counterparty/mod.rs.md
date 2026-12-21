# Ownership

This file owns the financial / counterparty module surface contract for Risk `financial/counterparty`. The planned target `src/financial/counterparty/mod.rs` appears in the [pinned master](../../../RISK-DESIGN.md) at source line 445.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. Expose the mapped local interfaces: `collateral_effect_reference.rs`, `counterparty_exposure.rs`, `counterparty_limit.rs`, `counterparty_monitoring.rs`, `counterparty_reference.rs`, `current_exposure.rs`, `netting_agreement_reference.rs`, `potential_future_exposure.rs`, `wrong_way_risk.rs`. Importing the module commits nothing and changes no authority.

Counterparty facade preserves referenced entity, valuation cutoff and distinct observed versus potential exposure.

# Integration

```text
qualified input snapshot and reviewed assumptions
   ↓
financial / counterparty module surface
   ↓
risk estimates and financial owner review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible financial / counterparty module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic entity E has USD10 observed and USD15 projected exposure; output differentiates measure types without summing them as observed.

Apply [R02](../../../RISK-ACCEPTANCE-171.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
