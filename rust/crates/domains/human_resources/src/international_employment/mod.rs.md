# Ownership

This file owns the international employment module surface contract for Human Resources `international_employment`. Planned target `src/international_employment/mod.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1113. No Rust crate exists here at this pin.

Exact planned placement: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 1113; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Keep contractor, volunteer and employee relationships distinct according to qualified records, not inferred legal status. Adopt changes prospectively unless independently approved with explicit historical effect. Store permit and jurisdiction verification as owner references, not a decision about legal permission. Expose these declared child interfaces: `cross_border/`, `expatriate/`, `home_country_reference.rs`, `host_country_reference.rs`, `international_assignment.rs`, `international_benefits_reference.rs`, `legal_employer_reference.rs`, `verification.rs`, `work_authorisation/`. Importing them does not create a workforce record, grant access or execute an effect.

Reconciliation rule: International assignment descriptors preserve separate opaque home/host jurisdiction references and employment relationship type, while an external validity observation remains separate from the profile itself. No legal permission is inferred. Exact direct child contracts: `home_country_reference.rs`, `host_country_reference.rs`, `international_assignment.rs`, `international_benefits_reference.rs`, `legal_employer_reference.rs`, `verification.rs`. Direct child contracts: `home_country_reference.rs`, `host_country_reference.rs`, `international_assignment.rs`, `international_benefits_reference.rs`, `legal_employer_reference.rs`, `verification.rs`.

# Integration

```text
authorized contract, profile and governing terms references
   ↓
international employment module surface
   ↓
employment and qualified payroll intake
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible international employment module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TermsUnavailable`, `ContractConflict`, `JurisdictionUnresolved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ContractRef`, `WorkerId`, `TermsEdition`, `WorkerCategory`, `EffectiveInterval`, `JurisdictionRef`, `AcceptanceRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic assignment descriptors have the same label and distinct scope/edition references; A has a supplied observation reference and B lacks one. Both remain distinct, B is unknown, and neither record establishes legal authorization or activates an assignment.

Apply [C](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#c) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
