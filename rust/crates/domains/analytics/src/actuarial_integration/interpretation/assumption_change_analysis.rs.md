<!-- Assumption Change Analysis completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the assumption change analysis contract for Analytics `actuarial_integration/interpretation`. Planned target `src/actuarial_integration/interpretation/assumption_change_analysis.rs` appears in the [pinned master](../../../ANALYTICS-DESIGN.md) at source line 2012. The pinned owner design declares `src/actuarial_integration/interpretation/assumption_change_analysis.rs` at line 2012.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Delegate pure calculations. Require method, input evidence and domain applicability; preserve owner-qualified assumptions and uncertainty. A legacy scalar or signal cannot grant claims, pension funding, regulatory clearance or risk approval. Freeze assumption change analysis with its model, as-of cutoff and eligibility conditions. Forecast and observation must retain distinct result kinds and evidence.

# Integration

~~~text
registered calculation, Statistics, Actuarial and Risk owners
   ↓
Assumption Change Analysis completeness evidence
   ↓
qualified methodological output and interpretation
~~~

# Scalability

No semantic limit is imposed on eligible assumption change analysis inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MethodUnsupported`, `UnqualifiedInputs`, `IntervalUnavailable`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OwnerRef`, `MethodEdition`, `PopulationSnapshot`, `AssumptionVersion`, `Currency`, `Uncertainty`, `ConfidenceStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A pension analysis receives an expected return and an observed return of exactly zero. Keep the observed zero; missing actual stays Missing rather than substituting expected return. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `OwnerRef`, `MethodEdition`, `AssumptionVersion` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
