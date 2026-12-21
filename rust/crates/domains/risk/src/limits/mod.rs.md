# Ownership

This file owns the limits module surface contract for Risk `limits`. The planned target `src/limits/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 362.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Record identified threats to business objectives as reviewed observations, not confirmed loss or instructions. Proposed limits do not become approved controls without separate effective evidence. Expose the mapped local interfaces: `limit_breach.rs`, `limit_exception.rs`, `limit_hierarchy.rs`, `limit_history.rs`, `limit_measure.rs`, `limit_precondition.rs`, `limit_reservation.rs`, `limit_scope.rs`, `limit_utilization.rs`, `risk_limit.rs`. Importing the module commits nothing and changes no authority.

Limit utilization projection distinguishes configured limit values from qualified observations without authorizing transactions.

# Integration

```text
approved risk catalogue and scoped authority
   ↓
limits module surface
   ↓
risk assessment and review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible limits module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RiskScopeMismatch`, `LimitUnapproved`, `ModelUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `risk_id`, `model_edition`, `scope_id`, `appetite_ref`, `limit_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Threshold USD100 with observed USD70 and USD40 pending yields separate values; no allowed transaction decision.

Apply [R01](../../RISK-ACCEPTANCE-171.md#r01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
