# Ownership

This file owns the accommodations module surface contract for Human Resources `accommodations`. Planned target `src/accommodations/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2168. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:2168](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L2168).

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Allegation, evidence, response, decision and appeal are different states. No automated adverse employment decision. Restrict sensitive data by purpose and current membership; unverified signal is never a finding. Expose these declared child interfaces: `accommodation_decision.rs`, `accommodation_request.rs`, `accommodation_requirement.rs`, `accommodation_review.rs`, `confidential_evidence_reference.rs`, `equipment_requirement.rs`, `functional_restriction_reference.rs`, `schedule_adjustment.rs`, `verification.rs`, `workplace_adjustment.rs`. Importing them does not create a workforce record, grant access or execute an effect.

**File-specific invariant:** Expose ordinary HR administrative accommodation-request document references, independent review status and withheld personal information metadata only; no eligibility, employment action or medical interpretation. Direct owner-local child contracts: `accommodation_decision.rs.md`, `accommodation_request.rs.md`, `accommodation_requirement.rs.md`, `accommodation_review.rs.md`, `confidential_evidence_reference.rs.md`, `equipment_requirement.rs.md`, `functional_restriction_reference.rs.md`, `schedule_adjustment.rs.md`, `verification.rs.md`, `workplace_adjustment.rs.md`.

# Integration

```text
authorized case records and human-reviewed decisions
   ↓
accommodations module surface
   ↓
scoped case workers and independent appeal review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible accommodations module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `EvidenceUnverified`, `ReviewerIneligible`, `DisclosureDenied`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `CaseId`, `WorkerScope`, `PolicyEdition`, `AllegationRef`, `EvidenceRef`, `ReviewRef`, `DisclosurePurpose`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [K](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#k) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Synthetic office record A has request-document reference with independent review absent. Reader reports request pending without exposing reason, deciding accommodation or changing employment.

Original acceptance trace: `rust/crates/domains/human_resources/HUMAN-RESOURCES-ACCEPTANCE-153.md#k`. This is design qualification only; execution and owner acceptance remain NotRun.
