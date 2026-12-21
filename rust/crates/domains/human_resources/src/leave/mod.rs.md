# Ownership

This file owns the leave module surface contract for Human Resources `leave`. Planned target `src/leave/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1348. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Leave uses exact duration or qualified entitlement quantity, not Money. Separate requested, approved, reserved, consumed, cancelled and adjusted movements. Existing Payroll balances remain authoritative until reconciliation and approved cutover; no dual writes. Expose these declared child interfaces: `accounting_evidence.rs`, `accruals/`, `adjustments/`, `balances/`, `categories/`, `coverage_validation.rs`, `entitlements/`, `foundation/`, `leave_calendar.rs`, `payroll_evidence.rs`, `policies/`, `requests/`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

# Integration

```text
qualified operational entitlement and approved leave evidence
   ↓
leave module surface
   ↓
leave reconciliation and downstream payroll review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible leave module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `EntitlementUnknown`, `InsufficientLeave`, `AdjustmentUnapproved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `EntitlementId`, `WorkerId`, `LeaveCategory`, `PolicyEdition`, `DurationUnit`, `MovementRef`, `Cutoff`, `BalanceStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [E](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#e) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

Pinned [owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L1348); the target implementation file is planned, not present. Extend [E](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#e) using only isolated synthetic data.

The facade routes request and approval separately: a 0.75-unit request does not affect 2.50 available; after approved consumption the authoritative result is 1.75 once. Replay returns the original result; facade does not own leave balances.

Record input revisions, observed result and independent owner effects. **NotRun.**
