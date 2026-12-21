# Ownership

This file owns the assessment / quantitative module surface contract for Risk `assessment/quantitative`. The planned target `src/assessment/quantitative/mod.rs` appears in the [pinned master](../../../RISK-DESIGN.md) at source line 317.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. Expose the mapped local interfaces: `expected_loss_result.rs`, `frequency_inputs.rs`, `loss_inputs.rs`, `probability_inputs.rs`, `quantitative_result.rs`, `severity_inputs.rs`, `uncertainty_result.rs`, `unexpected_loss_result.rs`. Importing the module commits nothing and changes no authority.

Quantitative result retains source snapshot, assumptions and stated loss measure; unsupported results remain unqualified.

# Integration

```text
qualified input snapshot and reviewed assumptions
   ↓
assessment / quantitative module surface
   ↓
risk estimates and financial owner review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible assessment / quantitative module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic result 20 is supplied without frequency assumptions; expose incomplete evidence rather than treating 20 as observed loss.

Apply [R02](../../../RISK-ACCEPTANCE-171.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
