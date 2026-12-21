# Ownership

This file owns the actuarial / insurance module surface contract for Risk `actuarial/insurance`. The planned target `src/actuarial/insurance/mod.rs` appears in the [pinned master](../../../RISK-DESIGN.md) at source line 509.

Exact repository placement verified against pinned master line 509; planned design only, not implementation evidence.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. Expose the mapped local interfaces: `catastrophe_risk.rs`, `claims_risk.rs`, `insurance_risk_monitoring.rs`, `premium_risk.rs`, `reinsurance_risk.rs`, `reserve_risk.rs`, `underwriting_risk.rs`. Importing the module commits nothing and changes no authority.

Reconciliation rule: Keep independently supplied reserve, claims and premium result observations scoped to method edition and evidence cutoff; no underwriting adjudication follows from module import. Exact direct descriptors: catastrophe_risk.rs, claims_risk.rs, insurance_risk_monitoring.rs, premium_risk.rs, reinsurance_risk.rs, reserve_risk.rs, underwriting_risk.rs.

# Integration

```text
qualified input snapshot and reviewed assumptions
   ↓
actuarial / insurance module surface
   ↓
risk estimates and financial owner review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible actuarial / insurance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two supplied reserve observations refer to the same plan but different observation dates; retain both without deriving a claim or changing coverage.

Apply [R02](../../../RISK-ACCEPTANCE-171.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
