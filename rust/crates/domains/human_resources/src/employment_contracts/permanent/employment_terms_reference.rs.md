<!-- Employment contracts / employment terms reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the employment terms reference contract for Human Resources `employment_contracts/permanent`. Planned target `src/employment_contracts/permanent/employment_terms_reference.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 699. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Keep contractor, volunteer and employee relationships distinct according to qualified records, not inferred legal status. Adopt changes prospectively unless independently approved with explicit historical effect. Store permit and jurisdiction verification as owner references, not a decision about legal permission. Employment terms reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. References to workers or eligibility are opaque synthetic IDs in fixtures; do not copy private source fields. No role grant, remittance or journal effect follows merely from this record.

# Integration

~~~text
authorized contract, profile and governing terms references
   ↓
Employment contracts / employment terms reference
   ↓
employment and qualified payroll intake
~~~

# Scalability

No semantic limit is imposed on eligible employment terms reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TermsUnavailable`, `ContractConflict`, `JurisdictionUnresolved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ContractRef`, `WorkerId`, `TermsEdition`, `WorkerCategory`, `EffectiveInterval`, `JurisdictionRef`, `AcceptanceRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** Use synthetic IDs and the stated Rev176 case as crosswalk evidence. Positive fixture and a single violating variant must distinguish this rule: Employment terms reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Denied or repeated input cannot create a second owner receipt.
