# Ownership

This file owns the integration module surface contract for Human Resources `integration`. Planned target `src/integration/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2862. No Rust crate exists here at this pin.

Exact repository placement verified against pinned master line 2862; planned design only, not implementation evidence.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

A handoff preserves owner identity, subject scope, exact source revision and typed lifecycle evidence; employment, permission, money and posting are independently qualified. Expose these declared child interfaces: `accounting/`, `analytics/`, `assets/`, `audit/`, `automation/`, `budgeting/`, `compatibility.rs`, `compliance/`, `contracts/`, `costing/`, `departmental/`, `equity/`, `failure_semantics.rs`, `identity/`, `insurance/`, `maintenance/`, `manufacturing/`, `operation_identity.rs`, `payables/`, `payroll/`, `pensions/`, `procurement/`, `projects/`, `reporting/`, `risk/`, `security/`, `taxation/`, `transport/`, `workflow/`. Importing them does not create a workforce record, grant access or execute an effect.

Reconciliation rule: Operation identity, compatibility version and failure metadata remain independent and do not confer completion. Direct owner-local children: operation_identity.rs, failure_semantics.rs, compatibility.rs.

# Integration

```text
qualified employment reference or independently owned source evidence
   ↓
integration module surface
   ↓
authorized HR consumer or specialist record owner
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible integration module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnqualified`, `AuthorityMismatch`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `BookId`, `EmploymentId`, `AssignmentId`, `SourceOwner`, `SourceRef`, `Revision`, `EffectivePeriod`, `QualifiedStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): An import descriptor with supported schema reports an unresolved owner outcome; retain the original ID and do not infer accepted employment action.

Apply [T](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#t) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
