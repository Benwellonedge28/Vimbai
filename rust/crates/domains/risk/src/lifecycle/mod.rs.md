# Ownership

This file owns the lifecycle module surface contract for Risk `lifecycle`. The planned target `src/lifecycle/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 962.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Record identified threats to business objectives as reviewed observations, not confirmed loss or instructions. Proposed limits do not become approved controls without separate effective evidence. Expose the mapped local interfaces: `acceptance.rs`, `assessment.rs`, `closure.rs`, `escalation.rs`, `evaluation.rs`, `identification.rs`, `monitoring.rs`, `reassessment.rs`, `reopening.rs`, `state_machine.rs`, `treatment.rs`. Importing the module commits nothing and changes no authority.

Lifecycle statuses bind to a specific risk revision and do not change underlying recognition or owner state.

# Integration

```text
approved risk catalogue and scoped authority
   ↓
lifecycle module surface
   ↓
risk assessment and review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RiskScopeMismatch`, `LimitUnapproved`, `ModelUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `risk_id`, `model_edition`, `scope_id`, `appetite_ref`, `limit_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Revision R1 has a closed review record and R2 remains open; querying R2 does not inherit R1 closure.

Apply [R01](../../RISK-ACCEPTANCE-171.md#r01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
