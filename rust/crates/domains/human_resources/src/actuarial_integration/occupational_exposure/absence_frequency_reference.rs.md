<!-- Absence Frequency Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the absence frequency reference contract for Human Resources `actuarial_integration/occupational_exposure`. Planned target `src/actuarial_integration/occupational_exposure/absence_frequency_reference.rs` appears in the [pinned master](../../../HUMAN-RESOURCES-DESIGN.md) at source line 2538. No Rust crate exists here at this pin. The pinned owner design declares `src/actuarial_integration/occupational_exposure/absence_frequency_reference.rs` at line 2538.

# Does not own

This file does not own authentication, access grants, Departmental structure, monetary Payroll calculations, Accounting recognition, Ledger posting, settlement or legal and medical decisions.

# Invariants

Actuals, scenarios and coverage gaps stay distinct. Delegate estimation, formula and model work to owners. No individualized sensitive inference or automated employment decision. Disclose only reviewed eligible cohort output. Keep original absence frequency reference observation and explicit duration/time basis. Apply the qualified policy only after source review; a schedule or observation is not an approved calculation input.

# Integration

~~~text
qualified aggregate observations and approved forecasts
   ↓
Absence Frequency Reference
   ↓
planning and independent human review
~~~

# Scalability

No semantic limit is imposed on eligible absence frequency reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `IncompletePopulation`, `DisclosureBlocked`, `ModelUnavailable`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `DatasetEdition`, `Scope`, `CohortRef`, `ObservationCutoff`, `ModelEdition`, `OutcomeKind`, `DisclosureStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A forecast calls for 11 filled positions while 9 appointments are qualified. Report 9 observed and 2 projected gap; missing attendance does not mean absence or cause adverse action. In the absence frequency reference projection, assert the precise module-specific invariant above and that no owner state is mutated by inspecting this result.
