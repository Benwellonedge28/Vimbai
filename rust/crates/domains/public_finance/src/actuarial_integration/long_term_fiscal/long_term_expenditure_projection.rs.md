<!-- Public_Finance long term expenditure projection contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the long term expenditure projection contract for Public Finance `actuarial_integration/long_term_fiscal`. Planned target `src/actuarial_integration/long_term_fiscal/long_term_expenditure_projection.rs` appears in the pinned master at source line 2340. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Keep base, adverse and other scenario assumptions and periods separate; do not label projections actual. Public Finance records assumptions and policy interpretation, not competing Forecasting, Actuarial, risk or calculation engines. Label long term expenditure projection with its qualified source assumptions, horizon and uncertainty. It is never reported as a verified actual or executable decision.

# Integration

~~~text
qualified projections and approved model providers
   ↓
Public_Finance long term expenditure projection contract
   ↓
fiscal scenario assessment
~~~

# Scalability

No semantic limit is imposed on eligible long term expenditure projection inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `ModelUnqualified`, `HorizonMismatch`, `MissingAssumption`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ScenarioId`, `ModelEdition`, `AssumptionRef`, `ObservationRevision`, `Horizon`, `Currency`, `Uncertainty`, `ResultKind`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** A guarantee estimate spans USD 5–15 under an approved stress input while no trigger is evidenced; report only projected range and existing exposure, never an actual liability of USD 10. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: For long term expenditure projection, compare a qualified closed snapshot to the same amounts from a later edition containing pending evidence. The earlier edition cannot acquire later evidence or label it an actual.
