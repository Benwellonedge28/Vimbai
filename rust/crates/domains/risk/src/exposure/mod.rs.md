# Ownership

This file owns the exposure module surface contract for Risk `exposure`. The planned target `src/exposure/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 375.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. Expose the mapped local interfaces: `contingent_exposure.rs`, `exposure_aggregation.rs`, `exposure_measure.rs`, `exposure_reconciliation.rs`, `exposure_record.rs`, `exposure_reference.rs`, `exposure_snapshot.rs`, `exposure_source.rs`, `gross_exposure.rs`, `net_exposure.rs`, `off_balance_sheet_exposure.rs`, `potential_exposure.rs`. Importing the module commits nothing and changes no authority.

Exposure facade retains gross and net measures with explicit scope and qualifying source basis.

# Integration

```text
qualified input snapshot and reviewed assumptions
   ↓
exposure module surface
   ↓
risk estimates and financial owner review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible exposure module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Gross USD50 and supplied net USD30 retain separate measures; if netting basis missing, do not label gross USD50 as net.

Apply [R02](../../RISK-ACCEPTANCE-171.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
