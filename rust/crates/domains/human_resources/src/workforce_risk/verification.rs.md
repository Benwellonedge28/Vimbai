# Ownership

This file owns the verification contract for Human Resources `workforce_risk`. Planned target `src/workforce_risk/verification.rs` appears in the [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2588. No Rust crate exists here at this pin.

Exact planned placement: [pinned master](../../HUMAN-RESOURCES-DESIGN.md) at source line 2588; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Actuals, scenarios and coverage gaps stay distinct. Delegate estimation, formula and model work to owners. No individualized sensitive inference or automated employment decision. Disclose only reviewed eligible cohort output. Verification retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute.

Reconciliation rule: A workforce record-verification descriptor retains the supplied review artifact and source edition and cannot infer worker risk or qualification.

# Integration

```text
qualified aggregate observations and approved forecasts
   ↓
verification
   ↓
planning and independent human review
```

Check current scoped authority and original owner evidence. This interface cannot derive a pay run, grant access, create a medical decision or perform an adverse employment action from a label or signal.

# Scalability

No semantic limit is imposed on eligible verification inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `IncompletePopulation`, `DisclosureBlocked`, `ModelUnavailable`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `DatasetEdition`, `Scope`, `CohortRef`, `ObservationCutoff`, `ModelEdition`, `OutcomeKind`, `DisclosureStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): A toy department record attaches review memorandum M1 version 3 with no finding; read M1 and finding absent.

Apply [P](../../HUMAN-RESOURCES-ACCEPTANCE-153.md#p) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
