<!-- Src Working Capital interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cash_conversion_cycle.rs`, `inventory_days.rs`, `operating_cycle.rs`, `payable_days.rs`, `receivable_days.rs`, `working_capital_analysis.rs`, `working_capital_drivers.rs`, `working_capital_intensity.rs`, `working_capital_profile.rs`, `working_capital_reference.rs`, `working_capital_trend.rs`. The pinned owner design declares `src/working_capital/mod.rs` at line 1419.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Require comparable eligible values and declared denominator basis. Distinguish cleared, pending, restricted, projected, applied and reconciled amounts. Cash availability analytics cannot authorize a transfer or replace treasury policy. Expose these mapped children: `cash_conversion_cycle.rs`, `inventory_days.rs`, `operating_cycle.rs`, `payable_days.rs`, `receivable_days.rs`, `working_capital_analysis.rs`, `working_capital_drivers.rs`, `working_capital_intensity.rs`, `working_capital_profile.rs`, `working_capital_reference.rs`, `working_capital_trend.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `cash_conversion_cycle.rs`, `inventory_days.rs`, `operating_cycle.rs`, `payable_days.rs`, `receivable_days.rs`, `working_capital_analysis.rs`, `working_capital_drivers.rs`, `working_capital_intensity.rs`, `working_capital_profile.rs`, `working_capital_reference.rs`, `working_capital_trend.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified finance, cost, budget and domain evidence
   ↓
Src Working Capital interface composition
   ↓
compare liquidity and performance without source writes
~~~

# Scalability

No semantic limit is imposed on eligible working capital module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `AmountUnverified`, `UndefinedDenominator`, `IncompatibleBasis`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SourceOwner`, `SourceRevision`, `Currency`, `MethodEdition`, `ExposureState`, `Amount`, `TimeBasis`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. A USD 100 invoice with verified but unapplied USD 30 collection remains USD 100 outstanding. Once application is qualified, report USD 70 outstanding at the new cutoff; do not double subtract on replay. For this module, compare closure over `cash_conversion_cycle.rs`, `inventory_days.rs`, `operating_cycle.rs`, `payable_days.rs`, `receivable_days.rs`, `working_capital_analysis.rs`, `working_capital_drivers.rs`, `working_capital_intensity.rs`, `working_capital_profile.rs`, `working_capital_reference.rs`, `working_capital_trend.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
