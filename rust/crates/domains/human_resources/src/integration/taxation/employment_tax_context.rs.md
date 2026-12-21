# Ownership

This file owns the employment tax context contract for Human Resources `integration/taxation`. Planned target `src/integration/taxation/employment_tax_context.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 2899. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

A handoff preserves owner identity, subject scope, exact source revision and typed lifecycle evidence; employment, permission, money and posting are independently qualified. Taxation owns rule application and filing; no legal conclusion follows from an employment label. Carry employment tax context as an explicit scoped element of the integration / taxation contract. Retain declared source and distinction between requested, approved, accepted and incomplete.

Bind the supplied employment context to assignment scope and source edition; do not infer tax obligations.

# Integration

```text
qualified employment tax context
   ↓
employment tax context
   ↓
Taxation input review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible employment tax context inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnqualified`, `AuthorityMismatch`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `BookId`, `EmploymentId`, `AssignmentId`, `SourceOwner`, `SourceRef`, `Revision`, `EffectivePeriod`, `QualifiedStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Context T1 for assignment A1 cannot qualify A2 despite equal earnings; no tax liability is inferred.

Apply [T](../../../HUMAN-RESOURCES-ACCEPTANCE-153.md#t) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
