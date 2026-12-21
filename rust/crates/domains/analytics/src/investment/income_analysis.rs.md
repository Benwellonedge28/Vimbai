<!-- Income Analysis typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the income analysis contract for Analytics `investment`. Planned target `src/investment/income_analysis.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 1827. The pinned owner design declares `src/investment/income_analysis.rs` at line 1827.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Lifecycle and currency effects inherit owner facts. Quoted valuation is not sale, control transfer, settled cash or recognized gain. Physical, accepted, incurred, forecast and posted figures are separate states. Keep income analysis attached to the exact qualified investment record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable.

# Integration

~~~text
qualified record owners and inventory/valuation evidence
   ↓
Income Analysis typed evidence
   ↓
historical asset and project analysis
~~~

# Scalability

No semantic limit is imposed on eligible income analysis inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `SourceMissing`, `OwnershipUnverified`, `QuantityMismatch`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SubjectId`, `Scope`, `SourceRevision`, `LifecycleState`, `MeasureUnit`, `Currency`, `AsOf`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Ten dispatched units include seven accepted. Inventory analytics records 7 qualified accepted and 3 pending, not 10 accepted; no stock or journal is written. For this typed boundary: Two observed sources use the same visible label under distinct `Scope` values. Retain only matching `SourceRevision` for the requested scope and keep ambiguous `LifecycleState` unresolved. Use a local synthetic fixture; observe no source writes.
