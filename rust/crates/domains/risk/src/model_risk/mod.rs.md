# Ownership

This file owns the model risk module surface contract for Risk `model_risk`. The planned target `src/model_risk/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 698.

Exact planned location: [pinned master](../../RISK-DESIGN.md) line 698; design only, not implementation or execution evidence.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Record identified threats to business objectives as reviewed observations, not confirmed loss or instructions. Proposed limits do not become approved controls without separate effective evidence. Expose the mapped local interfaces: `independent_validation.rs`, `model_applicability.rs`, `model_approval.rs`, `model_assumptions.rs`, `model_drift.rs`, `model_inventory.rs`, `model_limitations.rs`, `model_override.rs`, `model_reference.rs`, `model_retirement.rs`, `model_uncertainty.rs`, `model_validation.rs`. Importing the module commits nothing and changes no authority.

Reconciliation rule: Model-risk report references exact model version and observed limitations independently from projected output. Exact direct child contracts: `independent_validation.rs`, `model_applicability.rs`, `model_approval.rs`, `model_assumptions.rs`, `model_drift.rs`, `model_inventory.rs`, `model_limitations.rs`, `model_override.rs`, `model_reference.rs`, `model_retirement.rs`, `model_uncertainty.rs`, `model_validation.rs`.

# Integration

```text
approved risk catalogue and scoped authority
   ↓
model risk module surface
   ↓
risk assessment and review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible model risk module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RiskScopeMismatch`, `LimitUnapproved`, `ModelUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `risk_id`, `model_edition`, `scope_id`, `appetite_ref`, `limit_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Version M1 has reviewed limitation L1; M2 exists but no review, so M2 status remains unknown.

Apply [R01](../../RISK-ACCEPTANCE-171.md#r01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
