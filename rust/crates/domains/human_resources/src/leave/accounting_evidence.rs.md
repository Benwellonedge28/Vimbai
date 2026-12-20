<!-- Leave / accounting evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the accounting evidence contract for Human Resources `leave`. Planned target `src/leave/accounting_evidence.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1412. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Leave uses exact duration or qualified entitlement quantity, not Money. Separate requested, approved, reserved, consumed, cancelled and adjusted movements. Existing Payroll balances remain authoritative until reconciliation and approved cutover; no dual writes. Accounting evidence retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. References to workers or eligibility are opaque synthetic IDs in fixtures; do not copy private source fields. No role grant, remittance or journal effect follows merely from this record.

# Integration

~~~text
qualified operational entitlement and approved leave evidence
   ↓
Leave / accounting evidence
   ↓
leave reconciliation and downstream payroll review
~~~

# Scalability

No semantic limit is imposed on eligible accounting evidence inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `EntitlementUnknown`, `InsufficientLeave`, `AdjustmentUnapproved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `EntitlementId`, `WorkerId`, `LeaveCategory`, `PolicyEdition`, `DurationUnit`, `MovementRef`, `Cutoff`, `BalanceStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Use synthetic IDs and the stated Rev176 case as crosswalk evidence. Positive fixture and a single violating variant must distinguish this rule: Accounting evidence retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Denied or repeated input cannot create a second owner receipt.
