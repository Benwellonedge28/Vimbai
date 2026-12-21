# Ownership

This file owns the equipment assignment request contract for Human Resources `integration/assets`. Planned target `src/integration/assets/equipment_assignment_request.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at pinned source line 2902. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

A handoff preserves owner identity, subject scope, exact source revision and typed lifecycle evidence; employment, permission, money and posting are independently qualified. Assets owns custody and settlement status. Exit completion does not prove equipment returned. Carry equipment assignment request as an explicit scoped element of the integration / assets contract. Retain declared source and distinction between requested, approved, accepted and incomplete.

Carry a scoped administrative equipment-assignment request without recording custody, acceptance or instruction to operate equipment.

# Integration

```text
approved equipment assignment or return evidence
   ↓
equipment assignment request
   ↓
Asset custody coordination
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible equipment assignment request inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnqualified`, `AuthorityMismatch`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `BookId`, `EmploymentId`, `AssignmentId`, `SourceOwner`, `SourceRef`, `Revision`, `EffectivePeriod`, `QualifiedStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): A request nominates asset A for department D at shift S. Asset owner receipt for a different asset or period is unrelated; pending request never counts as custody change.

Original acceptance context: Apply [T](../../../HUMAN-RESOURCES-ACCEPTANCE-153.md#t) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
