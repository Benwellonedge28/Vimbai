# Ownership

This file owns the financial / solvency module surface contract for Risk `financial/solvency`. The planned target `src/financial/solvency/mod.rs` appears in the [pinned master](../../../RISK-DESIGN.md) at source line 487.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. Expose the mapped local interfaces: `capital_adequacy_result.rs`, `financial_distress_result.rs`, `going_concern_indicators.rs`, `leverage_result.rs`, `solvency_assessment.rs`, `solvency_monitoring.rs`. Importing the module commits nothing and changes no authority.

Solvency assessments retain their supplied ratio bases and missing-coverage flags rather than producing unsupported conclusions.

# Integration

```text
qualified input snapshot and reviewed assumptions
   ↓
financial / solvency module surface
   ↓
risk estimates and financial owner review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible financial / solvency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two candidate ratio results agree numerically, one lacks source basis; only the complete record has qualified coverage.

Apply [R02](../../../RISK-ACCEPTANCE-171.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
