<!-- Analytics attribution reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the attribution reconciliation contract for Analytics `attribution`. Planned target `src/attribution/attribution_reconciliation.rs` appears in the pinned master at source line 2510.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

A comparison requires comparable scale, period, currency and grain. Distinguish descriptive association, alternative hypotheses and verified causal explanation. Reconciliation must account for interactions and unexplained residual, not hide them. Keep attribution reconciliation attached to the exact qualified attribution record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable.

# Integration

~~~text
qualified actuals and comparable baselines
   ↓
Analytics attribution reconciliation contract
   ↓
analyst review and source owners
~~~

# Scalability

No semantic limit is imposed on eligible attribution reconciliation inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `BaselineIncompatible`, `InsufficientEvidence`, `ResidualUnresolved`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `BaselineSnapshot`, `ActualSnapshot`, `Currency`, `MethodEdition`, `Delta`, `Residual`, `HypothesisStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** A USD 30 change has USD 20 explained and USD 10 unresolved. Both are shown, and a correlation signal without supporting evidence does not become a cause. Verify the attribution reconciliation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
