<!-- Analytics combined ratio reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the combined ratio reference contract for Analytics `insurance`. Planned target `src/insurance/combined_ratio_reference.rs` appears in the pinned master at source line 1929.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Delegate pure calculations. Require method, input evidence and domain applicability; preserve owner-qualified assumptions and uncertainty. A legacy scalar or signal cannot grant claims, pension funding, regulatory clearance or risk approval. Combined ratio reference uses compatible unit/period/denominator evidence and a declared sign or direction convention. Incomplete input cannot become a numeric conclusion.

# Integration

~~~text
registered calculation, Statistics, Actuarial and Risk owners
   ↓
Analytics combined ratio reference contract
   ↓
qualified methodological output and interpretation
~~~

# Scalability

No semantic limit is imposed on eligible combined ratio reference inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MethodUnsupported`, `UnqualifiedInputs`, `IntervalUnavailable`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OwnerRef`, `MethodEdition`, `PopulationSnapshot`, `AssumptionVersion`, `Currency`, `Uncertainty`, `ConfidenceStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** A pension analysis receives an expected return and an observed return of exactly zero. Keep the observed zero; missing actual stays Missing rather than substituting expected return. Verify the combined ratio reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
