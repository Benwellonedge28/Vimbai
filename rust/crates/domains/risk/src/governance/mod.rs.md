# Ownership

This file owns the governance module surface contract for Risk `governance`. The planned target `src/governance/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 858.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Record identified threats to business objectives as reviewed observations, not confirmed loss or instructions. Proposed limits do not become approved controls without separate effective evidence. Expose the mapped local interfaces: `approval_reference.rs`, `committee_reference.rs`, `exception_authority.rs`, `governance_history.rs`, `governance_profile.rs`, `independent_review.rs`, `responsibility_assignment.rs`, `risk_acceptance_authority.rs`, `risk_mandate.rs`, `risk_owner_reference.rs`. Importing the module commits nothing and changes no authority.

Governance facade distinguishes assigned ownership and supplied review decisions from approved actions.

# Integration

```text
approved risk catalogue and scoped authority
   ↓
governance module surface
   ↓
risk assessment and review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible governance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RiskScopeMismatch`, `LimitUnapproved`, `ModelUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `risk_id`, `model_edition`, `scope_id`, `appetite_ref`, `limit_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Risk R has an owner reference but no review outcome; returned governance record remains awaiting review.

Apply [R01](../../RISK-ACCEPTANCE-171.md#r01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
