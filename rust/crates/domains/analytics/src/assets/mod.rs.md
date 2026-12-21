<!-- Src Assets interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `asset_age_profile.rs`, `asset_composition.rs`, `asset_concentration.rs`, `asset_condition_reference.rs`, `asset_dataset.rs`, `asset_performance.rs`, `asset_replacement_profile.rs`, `asset_turnover.rs`, `asset_utilisation.rs`, `capital_expenditure_analysis.rs`, `depreciation_analysis.rs`, `impairment_reference.rs`. The pinned owner design declares `src/assets/mod.rs` at line 1865.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Lifecycle and currency effects inherit owner facts. Quoted valuation is not sale, control transfer, settled cash or recognized gain. Physical, accepted, incurred, forecast and posted figures are separate states. Expose these mapped children: `asset_age_profile.rs`, `asset_composition.rs`, `asset_concentration.rs`, `asset_condition_reference.rs`, `asset_dataset.rs`, `asset_performance.rs`, `asset_replacement_profile.rs`, `asset_turnover.rs`, `asset_utilisation.rs`, `capital_expenditure_analysis.rs`, `depreciation_analysis.rs`, `impairment_reference.rs`. Module import does not execute work. Verify the declared composition of these previously qualified child contracts: `asset_age_profile.rs`, `asset_composition.rs`, `asset_concentration.rs`, `asset_condition_reference.rs`, `asset_dataset.rs`, `asset_performance.rs`, `asset_replacement_profile.rs`, `asset_turnover.rs`, `asset_utilisation.rs`, `capital_expenditure_analysis.rs`, `depreciation_analysis.rs`, `impairment_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified record owners and inventory/valuation evidence
   ↓
Src Assets interface composition
   ↓
historical asset and project analysis
~~~

# Scalability

No semantic limit is imposed on eligible assets module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `SourceMissing`, `OwnershipUnverified`, `QuantityMismatch`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SubjectId`, `Scope`, `SourceRevision`, `LifecycleState`, `MeasureUnit`, `Currency`, `AsOf`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Ten dispatched units include seven accepted. Inventory analytics records 7 qualified accepted and 3 pending, not 10 accepted; no stock or journal is written. For this module, compare closure over `asset_age_profile.rs`, `asset_composition.rs`, `asset_concentration.rs`, `asset_condition_reference.rs`, `asset_dataset.rs`, `asset_performance.rs`, `asset_replacement_profile.rs`, `asset_turnover.rs`, `asset_utilisation.rs`, `capital_expenditure_analysis.rs`, `depreciation_analysis.rs`, `impairment_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
