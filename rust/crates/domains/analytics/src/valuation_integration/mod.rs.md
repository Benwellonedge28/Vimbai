<!-- Src Valuation Integration composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src valuation integration module surface and declared child composition, including `carrying_value_comparison.rs`, `market_value_analysis.rs`, `valuation_change_analysis.rs`, `valuation_date.rs`, `valuation_driver_analysis.rs`, `valuation_evidence.rs`, `valuation_methodology_reference.rs`, `valuation_request.rs`, `valuation_result_reference.rs`, `valuation_sensitivity.rs`, `valuation_uncertainty.rs`. The pinned owner design declares `src/valuation_integration/mod.rs` at line 2072.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Lifecycle and currency effects inherit owner facts. Quoted valuation is not sale, control transfer, settled cash or recognized gain. Physical, accepted, incurred, forecast and posted figures are separate states. Expose these mapped children: `carrying_value_comparison.rs`, `market_value_analysis.rs`, `valuation_change_analysis.rs`, `valuation_date.rs`, `valuation_driver_analysis.rs`, `valuation_evidence.rs`, `valuation_methodology_reference.rs`, `valuation_request.rs`, `valuation_result_reference.rs`, `valuation_sensitivity.rs`, `valuation_uncertainty.rs`. Module import does not execute work. Keep the previously verified interfaces `carrying_value_comparison.rs`, `market_value_analysis.rs`, `valuation_change_analysis.rs`, `valuation_date.rs`, `valuation_driver_analysis.rs`, `valuation_evidence.rs`, `valuation_methodology_reference.rs`, `valuation_request.rs`, `valuation_result_reference.rs`, `valuation_sensitivity.rs`, `valuation_uncertainty.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified record owners and inventory/valuation evidence
   ↓
Src Valuation Integration composition boundary
   ↓
historical asset and project analysis
~~~

# Scalability

No semantic limit is imposed on eligible valuation integration module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `SourceMissing`, `OwnershipUnverified`, `QuantityMismatch`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SubjectId`, `Scope`, `SourceRevision`, `LifecycleState`, `MeasureUnit`, `Currency`, `AsOf`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Ten dispatched units include seven accepted. Inventory analytics records 7 qualified accepted and 3 pending, not 10 accepted; no stock or journal is written. Exercise the composition with the verified neighboring interfaces `carrying_value_comparison.rs`, `market_value_analysis.rs`, `valuation_change_analysis.rs`, `valuation_date.rs`, `valuation_driver_analysis.rs`, `valuation_evidence.rs`, `valuation_methodology_reference.rs`, `valuation_request.rs`, `valuation_result_reference.rs`, `valuation_sensitivity.rs`, `valuation_uncertainty.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
