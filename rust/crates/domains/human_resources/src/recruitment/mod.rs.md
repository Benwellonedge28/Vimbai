# Ownership

This file owns the recruitment module surface contract for Human Resources `recruitment`. Planned target `src/recruitment/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 906. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Keep submitted application, selection review, authorized offer, offer acceptance and actual employment start separate. Treat background checks and references as scoped verified evidence only. No automated hiring, ranking for adverse selection, external outreach or access grants. Expose these declared child interfaces: `external_recruitment/`, `hiring_requirement.rs`, `internal_recruitment/`, `recruitment_approval.rs`, `recruitment_budget_reference.rs`, `recruitment_campaign.rs`, `recruitment_closure.rs`, `recruitment_identity.rs`, `recruitment_plan.rs`, `recruitment_request.rs`, `recruitment_status.rs`, `vacancy_reference.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

# Integration

```text
authorized candidate records and explicitly approved decisions
   ↓
recruitment module surface
   ↓
reviewed offers and employment intake
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible recruitment module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `SelectionUnreviewed`, `ConsentMissing`, `StartUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `CandidateId`, `ApplicationId`, `Scope`, `DecisionRef`, `EffectiveStart`, `ConsentOrPolicyRef`, `SourceRevision`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [B](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#b) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

Pinned [owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L906); the target implementation file is planned, not present. Extend [B](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#b) using only isolated synthetic data.

Route accepted offer independently from an active job and compare the exact offer and assignment revisions. Accepting a synthetic offer issues neither payroll eligibility nor account access; genuine replay returns one accepted-offer reference.

Record input revisions, observed result and independent owner effects. **NotRun.**
