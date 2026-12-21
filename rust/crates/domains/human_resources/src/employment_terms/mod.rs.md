# Ownership

This file owns the employment terms module surface contract for Human Resources `employment_terms`. Planned target `src/employment_terms/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 716. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Keep contractor, volunteer and employee relationships distinct according to qualified records, not inferred legal status. Adopt changes prospectively unless independently approved with explicit historical effect. Store permit and jurisdiction verification as owner references, not a decision about legal permission. Expose these declared child interfaces: `benefits_eligibility_reference.rs`, `collective_terms_reference.rs`, `confidentiality_reference.rs`, `leave_entitlement_reference.rs`, `notice_requirements.rs`, `probation_terms.rs`, `remuneration_reference.rs`, `statutory_terms_reference.rs`, `terms_definition.rs`, `terms_revision.rs`, `validation.rs`, `working_hours.rs`, `workplace_terms.rs`. Importing them does not create a workforce record, grant access or execute an effect.

# Integration

```text
authorized contract, profile and governing terms references
   ↓
employment terms module surface
   ↓
employment and qualified payroll intake
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible employment terms module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TermsUnavailable`, `ContractConflict`, `JurisdictionUnresolved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ContractRef`, `WorkerId`, `TermsEdition`, `WorkerCategory`, `EffectiveInterval`, `JurisdictionRef`, `AcceptanceRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

Apply [C](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#c) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L716) declares this planned module, not an active implementation. Extend [C](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#c) using isolated synthetic fixtures only.

Pending offered extension cannot change the old effective end or qualify new worked time. No payroll or Book effect.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
