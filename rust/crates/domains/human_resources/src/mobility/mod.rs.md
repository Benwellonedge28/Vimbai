# Ownership

This file owns the mobility module surface contract for Human Resources `mobility`. Planned target `src/mobility/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1092. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Separate requested departure, approved effective date, handover, independent access revocation, payroll settlement and retained history. Never remove past work or reactivate access on correcting an employment date; no automatic employment decision. Expose these declared child interfaces: `assignment_handover.rs`, `demotion.rs`, `internal_transfer.rs`, `mobility_approval.rs`, `mobility_effective_date.rs`, `mobility_request.rs`, `payroll_change_reference.rs`, `promotion.rs`, `relocation.rs`, `secondment.rs`, `temporary_reassignment.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

# Integration

```text
qualified transition and applicable effective dates
   ↓
mobility module surface
   ↓
employment history and independent settlement/access owners
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible mobility module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TransitionUnapproved`, `AccessNotReconciled`, `SettlementUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `CaseId`, `EmploymentId`, `TransitionRef`, `EffectiveAt`, `ReceiptRef`, `AuthorityRevision`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [H](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#h) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L1092) declares this planned module, not an active implementation. Extend [H](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#h) using isolated synthetic fixtures only.

An approved future reassignment retains current assignment and past evidence before the effective date. Keep current and future snapshots separate without payroll or membership changes.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
