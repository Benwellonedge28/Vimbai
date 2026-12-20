<!-- Tax Residency Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax residency reference contract for Human Resources `international_employment/cross_border`. Planned target `src/international_employment/cross_border/tax_residency_reference.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 1129. No Rust crate exists here at this pin. The pinned owner design declares `src/international_employment/cross_border/tax_residency_reference.rs` at line 1129.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Keep contractor, volunteer and employee relationships distinct according to qualified records, not inferred legal status. Adopt changes prospectively unless independently approved with explicit historical effect. Store permit and jurisdiction verification as owner references, not a decision about legal permission. Tax residency reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute.

# Integration

~~~text
authorized contract, profile and governing terms references
   ↓
Tax Residency Reference evidence boundary
   ↓
employment and qualified payroll intake
~~~

# Scalability

No semantic limit is imposed on eligible tax residency reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TermsUnavailable`, `ContractConflict`, `JurisdictionUnresolved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ContractRef`, `WorkerId`, `TermsEdition`, `WorkerCategory`, `EffectiveInterval`, `JurisdictionRef`, `AcceptanceRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** **NotRun.** A fixed-term contract extension is offered but not accepted. The previous effective end remains operative, and a pending offer cannot qualify worked time under the later period. At the tax residency reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Tax residency reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Compare source result, not an inferred write.
