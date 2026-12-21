<!-- Compensation Authority Control; planned design only, no implementation claimed. -->

# Ownership

This file owns the compensation authority control contract for Human Resources `controls`. Planned target `src/controls/compensation_authority_control.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2795. No Rust crate exists here at this pin. The pinned owner design declares `src/controls/compensation_authority_control.rs` at line 2795.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Record approval and evidence separately; never infer execution, legal applicability or compliance from a response or matching aggregate alone. A policy change preserves historical provenance and does not confer Book access. Qualify compensation authority control using independently authorized reviewer, scope, reason and expected revision. Any pending or unsupported decision remains inert.

# Integration

~~~text
approved governance and original evidence
   ↓
Compensation Authority Control
   ↓
verification and qualified handoff owners
~~~

# Scalability

No semantic limit is imposed on eligible compensation authority control inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `ApprovalStale`, `OutcomeUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `DecisionRef`, `ReceiptRef`, `EffectiveTime`, `VerificationStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An approval names worker W1 and assignment A1, but matching hours on assignment A2 remain unapproved; an equal aggregate does not qualify reconciliation. At the compensation authority control boundary, verify that qualify compensation authority control using independently authorized reviewer, scope, reason and expected revision. Record unfinished coverage separately.
