# Ownership

This file owns the privacy module surface contract for Human Resources `privacy`. Planned target `src/privacy/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 3458. No Rust crate exists here at this pin.

Exact owning design pin: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md:3458](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L3458).

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Detached record references and artifacts remain protected. Render minimum data, exclude secrets and sensitive existence signals, respect current qualified approval and retention. A former role or cached decision cannot provide access. Expose these declared child interfaces: `candidate_privacy.rs`, `compensation_confidentiality.rs`, `consent_reference.rs`, `data_minimisation.rs`, `dependant_privacy.rs`, `disciplinary_confidentiality.rs`, `employee_information_request.rs`, `employee_privacy.rs`, `erasure_requirements.rs`, `export_validation.rs`, `grievance_confidentiality.rs`, `lawful_basis_reference.rs`, `medical_information_protection.rs`, `personnel_information_classification.rs`, `purpose_limitation.rs`, `redaction_requirements.rs`, `retention_requirements.rs`, `selective_disclosure.rs`, `sensitive_information_requirements.rs`. Importing them does not create a workforce record, grant access or execute an effect.

**File-specific invariant:** Compose HR administrative privacy-record references for redaction, erasure and purpose limits without executing erasure or employment decisions. Direct owner-local child contracts: `candidate_privacy.rs.md`, `compensation_confidentiality.rs.md`, `consent_reference.rs.md`, `data_minimisation.rs.md`, `dependant_privacy.rs.md`, `disciplinary_confidentiality.rs.md`, `employee_information_request.rs.md`, `employee_privacy.rs.md`, `erasure_requirements.rs.md`, `export_validation.rs.md`, `grievance_confidentiality.rs.md`, `lawful_basis_reference.rs.md`, `medical_information_protection.rs.md`, `personnel_information_classification.rs.md`, `purpose_limitation.rs.md`, `redaction_requirements.rs.md`, `retention_requirements.rs.md`, `selective_disclosure.rs.md`, `sensitive_information_requirements.rs.md`.

# Integration

```text
protected source records and current authorization
   ↓
privacy module surface
   ↓
minimum-necessary personnel sharing
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible privacy module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AccessRevoked`, `PurposeMismatch`, `RetentionRestricted`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SubjectRef`, `Scope`, `Purpose`, `GrantRef`, `PolicyEdition`, `RetentionStatus`, `DisclosureEvidence`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [N](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#n) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Reader sees one reviewed redaction summary and one pending erasure request. Both remain independent; no private data is disclosed or removed.

Original acceptance trace: `rust/crates/domains/human_resources/HUMAN-RESOURCES-ACCEPTANCE-153.md#n`. This is design qualification only; execution and owner acceptance remain NotRun.
