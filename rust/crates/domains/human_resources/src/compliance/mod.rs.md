# Ownership

This file owns the compliance module surface contract for Human Resources `compliance`. Planned target `src/compliance/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 3488. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:3488](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L3488).

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Record approval and evidence separately; never infer execution, legal applicability or compliance from a response or matching aggregate alone. A policy change preserves historical provenance and does not confer Book access. Expose these declared child interfaces: `collective_agreement_compliance.rs`, `compliance_evidence.rs`, `employee_benefit_requirement_reference.rs`, `employee_privacy_compliance.rs`, `employment_classification_compliance.rs`, `employment_law_reference.rs`, `jurisdiction_reference.rs`, `leave_compliance.rs`, `minimum_rest_compliance.rs`, `occupational_safety_compliance.rs`, `regulatory_reporting_reference.rs`, `remuneration_requirement_reference.rs`, `statutory_employment_requirements.rs`, `termination_compliance.rs`, `work_authorisation_compliance.rs`, `working_time_compliance.rs`. Importing them does not create a workforce record, grant access or execute an effect.

**File-specific invariant:** Compose external ordinary HR administrative requirement-document references and independently reported review statuses, not compliance conclusions or workforce decisions. Direct owner-local child contracts: `collective_agreement_compliance.rs.md`, `compliance_evidence.rs.md`, `employee_benefit_requirement_reference.rs.md`, `employee_privacy_compliance.rs.md`, `employment_classification_compliance.rs.md`, `employment_law_reference.rs.md`, `jurisdiction_reference.rs.md`, `leave_compliance.rs.md`, `minimum_rest_compliance.rs.md`, `occupational_safety_compliance.rs.md`, `regulatory_reporting_reference.rs.md`, `remuneration_requirement_reference.rs.md`, `statutory_employment_requirements.rs.md`, `termination_compliance.rs.md`, `work_authorisation_compliance.rs.md`, `working_time_compliance.rs.md`.

# Integration

```text
approved governance and original evidence
   ↓
compliance module surface
   ↓
verification and qualified handoff owners
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible compliance module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `ApprovalStale`, `OutcomeUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `DecisionRef`, `ReceiptRef`, `EffectiveTime`, `VerificationStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [Q](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#q) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture fictional staff-record report P references external policy document R with no reviewed result. Reader displays R metadata and review unresolved, no employment effect.

Original acceptance trace: `rust/crates/domains/human_resources/HUMAN-RESOURCES-ACCEPTANCE-153.md#q`. This is design qualification only; execution and owner acceptance remain NotRun.
