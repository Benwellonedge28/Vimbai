# Ownership

This file owns the disciplinary module surface contract for Human Resources `disciplinary`. Planned target `src/disciplinary/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2052. No Rust crate exists here at this pin.

Exact planned location: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) line 2052; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Allegation, evidence, response, decision and appeal are different states. No automated adverse employment decision. Restrict sensitive data by purpose and current membership; unverified signal is never a finding. Expose these declared child interfaces: `allegation.rs`, `appeal.rs`, `applicable_policy_reference.rs`, `corrective_requirement.rs`, `decision_review.rs`, `disciplinary_case.rs`, `disciplinary_decision.rs`, `employee_response.rs`, `evidence_reference.rs`, `finding.rs`, `hearing/`, `notice_requirement.rs`, `verification.rs`, `warning_reference.rs`. Importing them does not create a workforce record, grant access or execute an effect.

Reconciliation rule: Disciplinary case catalog preserves opaque case identity and observed status without deciding consequences or exposing sensitive content. Exact direct child contracts: `allegation.rs`, `appeal.rs`, `applicable_policy_reference.rs`, `corrective_requirement.rs`, `decision_review.rs`, `disciplinary_case.rs`, `disciplinary_decision.rs`, `employee_response.rs`, `evidence_reference.rs`, `finding.rs`, `notice_requirement.rs`, `verification.rs`, `warning_reference.rs`.

# Integration

```text
authorized case records and human-reviewed decisions
   ↓
disciplinary module surface
   ↓
scoped case workers and independent appeal review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible disciplinary module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `EvidenceUnverified`, `ReviewerIneligible`, `DisclosureDenied`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `CaseId`, `WorkerScope`, `PolicyEdition`, `AllegationRef`, `EvidenceRef`, `ReviewRef`, `DisclosurePurpose`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic case IDs with distinct recorded states remain separate and contain no person details.

Apply [K](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#k) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
