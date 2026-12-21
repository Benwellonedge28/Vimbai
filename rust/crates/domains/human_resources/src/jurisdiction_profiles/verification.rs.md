# Ownership

This file owns the verification contract for Human Resources `jurisdiction_profiles`. Planned target `src/jurisdiction_profiles/verification.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2772. No Rust crate exists here at this pin.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Keep contractor, volunteer and employee relationships distinct according to qualified records, not inferred legal status. Adopt changes prospectively unless independently approved with explicit historical effect. Store permit and jurisdiction verification as owner references, not a decision about legal permission. Verification retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute.

Verify the supplied jurisdiction profile edition without treating profile registration as a legal determination.

# Integration

```text
authorized contract, profile and governing terms references
   ↓
verification
   ↓
employment and qualified payroll intake
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible verification inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TermsUnavailable`, `ContractConflict`, `JurisdictionUnresolved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ContractRef`, `WorkerId`, `TermsEdition`, `WorkerCategory`, `EffectiveInterval`, `JurisdictionRef`, `AcceptanceRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): An assignment pinned to J1 remains linked to J1 after publication of J2; no legal status is inferred.

Apply [C](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#c) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
