<!-- Analytics forecast error reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the forecast error reference contract for Analytics `forecasting/evaluation`. Planned target `src/forecasting/evaluation/forecast_error_reference.rs` appears in the pinned master at source line 1714.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Freeze training/inference cutoff and model approval. No future observation may inform a historic evaluation. Do not present model prediction or sensitivity output as a measured outcome, verified cash balance or authority to act. Freeze forecast error reference with its model, as-of cutoff and eligibility conditions. Forecast and observation must retain distinct result kinds and evidence.

# Integration

~~~text
approved model and as-of observations
   ↓
Analytics forecast error reference contract
   ↓
scenario, prediction and human review
~~~

# Scalability

No semantic limit is imposed on eligible forecast error reference inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ModelUnqualified`, `LookAheadDetected`, `IntervalUnavailable`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `ScenarioId`, `TrainingCutoff`, `ModelEdition`, `InputSnapshot`, `AssumptionRef`, `Prediction`, `Interval`, `Status`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** A prediction for June based on a May 31 cutoff cannot use a June observation. Lower and upper bounds remain separate from point estimate; an unavailable interval is not zero uncertainty. Verify the forecast error reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
