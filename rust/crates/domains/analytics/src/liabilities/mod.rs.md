<!-- Src Liabilities composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src liabilities module surface and declared child composition, including `contingent_exposure_reference.rs`, `financing_cost_analysis.rs`, `liability_composition.rs`, `liability_concentration.rs`, `liability_dataset.rs`, `liability_maturity.rs`, `liability_profile.rs`, `liability_trend.rs`, `obligation_coverage.rs`, `provision_analysis.rs`. The pinned owner design declares `src/liabilities/mod.rs` at line 1886.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Require comparable eligible values and declared denominator basis. Distinguish cleared, pending, restricted, projected, applied and reconciled amounts. Cash availability analytics cannot authorize a transfer or replace treasury policy. Expose these mapped children: `contingent_exposure_reference.rs`, `financing_cost_analysis.rs`, `liability_composition.rs`, `liability_concentration.rs`, `liability_dataset.rs`, `liability_maturity.rs`, `liability_profile.rs`, `liability_trend.rs`, `obligation_coverage.rs`, `provision_analysis.rs`. Module import does not execute work. Keep the previously verified interfaces `contingent_exposure_reference.rs`, `financing_cost_analysis.rs`, `liability_composition.rs`, `liability_concentration.rs`, `liability_dataset.rs`, `liability_maturity.rs`, `liability_profile.rs`, `liability_trend.rs`, `obligation_coverage.rs`, `provision_analysis.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified finance, cost, budget and domain evidence
   ↓
Src Liabilities composition boundary
   ↓
compare liquidity and performance without source writes
~~~

# Scalability

No semantic limit is imposed on eligible liabilities module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `AmountUnverified`, `UndefinedDenominator`, `IncompatibleBasis`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SourceOwner`, `SourceRevision`, `Currency`, `MethodEdition`, `ExposureState`, `Amount`, `TimeBasis`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A USD 100 invoice with verified but unapplied USD 30 collection remains USD 100 outstanding. Once application is qualified, report USD 70 outstanding at the new cutoff; do not double subtract on replay. Exercise the composition with the verified neighboring interfaces `contingent_exposure_reference.rs`, `financing_cost_analysis.rs`, `liability_composition.rs`, `liability_concentration.rs`, `liability_dataset.rs`, `liability_maturity.rs`, `liability_profile.rs`, `liability_trend.rs`, `obligation_coverage.rs`, `provision_analysis.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
