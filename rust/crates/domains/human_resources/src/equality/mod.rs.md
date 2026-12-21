# Ownership

This file owns the equality module surface contract for Human Resources `equality`. Planned target `src/equality/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2185. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:2185](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L2185).

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Allegation, evidence, response, decision and appeal are different states. No automated adverse employment decision. Restrict sensitive data by purpose and current membership; unverified signal is never a finding. Expose these declared child interfaces: `accessibility_requirements.rs`, `aggregate_representation_reference.rs`, `corrective_requirement.rs`, `discrimination_concern_reference.rs`, `equal_opportunity_policy.rs`, `equal_remuneration_review_reference.rs`, `fair_recruitment_requirements.rs`, `lawful_monitoring_requirements.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect.

**File-specific invariant:** Expose aggregate administrative workplace-document review metadata only, avoiding attributes, individual profiling or adverse decisions; external review is not a finding. Direct owner-local child contracts: `accessibility_requirements.rs.md`, `aggregate_representation_reference.rs.md`, `corrective_requirement.rs.md`, `discrimination_concern_reference.rs.md`, `equal_opportunity_policy.rs.md`, `equal_remuneration_review_reference.rs.md`, `fair_recruitment_requirements.rs.md`, `lawful_monitoring_requirements.rs.md`, `verification.rs.md`.

# Integration

```text
authorized case records and human-reviewed decisions
   ↓
equality module surface
   ↓
scoped case workers and independent appeal review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible equality module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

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

**File-specific proposed acceptance (NotRun):** Synthetic office report has externally authored equal-treatment review document pointer and pending outcome. Reader returns document metadata without personal attributes, ranking or action.

Original acceptance trace: `rust/crates/domains/human_resources/HUMAN-RESOURCES-ACCEPTANCE-153.md#k`. This is design qualification only; execution and owner acceptance remain NotRun.
