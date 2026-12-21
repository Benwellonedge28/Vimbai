# Ownership

This file owns the appetite module surface contract for Risk `appetite`. The planned target `src/appetite/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 350.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Record identified threats to business objectives as reviewed observations, not confirmed loss or instructions. Proposed limits do not become approved controls without separate effective evidence. Expose the mapped local interfaces: `appetite_allocation.rs`, `appetite_review.rs`, `appetite_statement.rs`, `appetite_utilization.rs`, `appetite_version.rs`, `risk_appetite.rs`, `risk_budget.rs`, `risk_capacity.rs`, `risk_tolerance.rs`. Importing the module commits nothing and changes no authority.

Appetite facade retains supplied statement edition and distinguishes thresholds from current utilization and independent authority.

# Integration

```text
approved risk catalogue and scoped authority
   ↓
appetite module surface
   ↓
risk assessment and review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible appetite module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RiskScopeMismatch`, `LimitUnapproved`, `ModelUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `risk_id`, `model_edition`, `scope_id`, `appetite_ref`, `limit_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Threshold record T2 replaces T1, but historical utilization remains linked to T1 and no decision is implied by threshold equality.

Apply [R01](../../RISK-ACCEPTANCE-171.md#r01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
