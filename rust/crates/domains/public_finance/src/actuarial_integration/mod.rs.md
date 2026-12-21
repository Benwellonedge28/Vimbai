# Ownership

This file owns the actuarial integration module surface contract for Public Finance `actuarial_integration`. Planned target `src/actuarial_integration/mod.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 2304. No Rust crate exists here at this pin.

Exact repository placement verified against pinned master line 2304; planned design only, not implementation evidence.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Keep base, adverse and other scenario assumptions and periods separate; do not label projections actual. Public Finance records assumptions and policy interpretation, not competing Forecasting, Actuarial, risk or calculation engines. Expose these declared child interfaces: `actuarial_context.rs`, `assumption_reference.rs`, `catastrophe/`, `demographic/`, `exposure_period.rs`, `guarantees/`, `healthcare/`, `long_term_fiscal/`, `model_validation_reference.rs`, `pensions/`, `population_reference.rs`, `social_protection/`, `uncertainty_reference.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect.

Reconciliation rule: Keep actuarial projection provenance distinct from recorded fiscal commitments. Direct owner-local children: actuarial_context.rs, population_reference.rs, exposure_period.rs, assumption_reference.rs, model_validation_reference.rs, uncertainty_reference.rs, verification.rs.

# Integration

```text
qualified projections and approved model providers
   ↓
actuarial integration module surface
   ↓
fiscal scenario assessment
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible actuarial integration module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `ModelUnqualified`, `HorizonMismatch`, `MissingAssumption`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ScenarioId`, `ModelEdition`, `AssumptionRef`, `ObservationRevision`, `Horizon`, `Currency`, `Uncertainty`, `ResultKind`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Projection P version 1 and updated P version 2 use equal totals but different assumptions; retain both dated references and do not replace observed actuals.

Apply [L](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#l) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
