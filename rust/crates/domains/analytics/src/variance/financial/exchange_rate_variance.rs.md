<!-- Analytics exchange rate variance contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the exchange rate variance contract for Analytics `variance/financial`. Planned target `src/variance/financial/exchange_rate_variance.rs` appears in the pinned master at source line 1663.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

A comparison requires comparable scale, period, currency and grain. Distinguish descriptive association, alternative hypotheses and verified causal explanation. Reconciliation must account for interactions and unexplained residual, not hide them. Exchange rate variance uses compatible unit/period/denominator evidence and a declared sign or direction convention. Incomplete input cannot become a numeric conclusion.

# Integration

~~~text
qualified actuals and comparable baselines
   ↓
Analytics exchange rate variance contract
   ↓
analyst review and source owners
~~~

# Scalability

No semantic limit is imposed on eligible exchange rate variance inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `BaselineIncompatible`, `InsufficientEvidence`, `ResidualUnresolved`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `BaselineSnapshot`, `ActualSnapshot`, `Currency`, `MethodEdition`, `Delta`, `Residual`, `HypothesisStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** A USD 30 change has USD 20 explained and USD 10 unresolved. Both are shown, and a correlation signal without supporting evidence does not become a cause. Verify the exchange rate variance result tracks its own scoped evidence; an unavailable owner result stays unresolved.
