# Ownership

This file owns the lawful check requirement contract for Human Resources `selection/background_checks`. Planned target `src/selection/background_checks/lawful_check_requirement.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 977. No Rust crate exists here at this pin.

Exact planned placement: [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 977; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Keep submitted application, selection review, authorized offer, offer acceptance and actual employment start separate. Treat background checks and references as scoped verified evidence only. No automated hiring, ranking for adverse selection, external outreach or access grants. Capture qualified reviewed check requirement and independent result only. No automatic screening, denial, external lookup or compulsory disclosure.

Reconciliation rule: Preserve the supplied requirement-document reference and exact edition, separate from observed check result without performing or recommending a check.

# Integration

```text
authorized candidate records and explicitly approved decisions
   ↓
lawful check requirement
   ↓
reviewed offers and employment intake
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible lawful check requirement inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `SelectionUnreviewed`, `ConsentMissing`, `StartUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `CandidateId`, `ApplicationId`, `Scope`, `DecisionRef`, `EffectiveStart`, `ConsentOrPolicyRef`, `SourceRevision`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): A fictional hiring case has requirement document R1 revision 2 and no result; read R1 and result missing.

Apply [B](../../../HUMAN-RESOURCES-ACCEPTANCE-153.md#b) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
