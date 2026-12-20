<!-- Compensatory Leave; planned design only, no implementation claimed. -->

# Ownership

This file owns the compensatory leave contract for Human Resources `leave/categories`. Planned target `src/leave/categories/compensatory_leave.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 1401. No Rust crate exists here at this pin. The pinned owner design declares `src/leave/categories/compensatory_leave.rs` at line 1401.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Leave uses exact duration or qualified entitlement quantity, not Money. Separate requested, approved, reserved, consumed, cancelled and adjusted movements. Existing Payroll balances remain authoritative until reconciliation and approved cutover; no dual writes. Carry compensatory leave as an explicit scoped element of the leave / categories contract. Retain declared source and distinction between requested, approved, accepted and incomplete.

# Integration

~~~text
qualified operational entitlement and approved leave evidence
   ↓
Compensatory Leave
   ↓
leave reconciliation and downstream payroll review
~~~

# Scalability

No semantic limit is imposed on eligible compensatory leave inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `EntitlementUnknown`, `InsufficientLeave`, `AdjustmentUnapproved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `EntitlementId`, `WorkerId`, `LeaveCategory`, `PolicyEdition`, `DurationUnit`, `MovementRef`, `Cutoff`, `BalanceStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. With 2.50 days held, 0.75 days requested has no consumption effect. Approved consumption leaves 1.75 days; duplicate delivery leaves that value unchanged. Missing quantity is not zero. In the compensatory leave projection verify: Leave uses exact duration or qualified entitlement quantity, not Money. No owner state changes when inspecting the result.
