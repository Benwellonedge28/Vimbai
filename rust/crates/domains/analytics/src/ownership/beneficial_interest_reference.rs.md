<!-- Analytics beneficial interest reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the beneficial interest reference contract for Analytics `ownership`. Planned target `src/ownership/beneficial_interest_reference.rs` appears in the pinned master at source line 1909.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Lifecycle and currency effects inherit owner facts. Quoted valuation is not sale, control transfer, settled cash or recognized gain. Physical, accepted, incurred, forecast and posted figures are separate states. Bind the beneficial interest reference to the qualified owner and exact immutable revision. It can explain a result but cannot promote an unknown source, grant access or perform a business effect.

# Integration

~~~text
qualified record owners and inventory/valuation evidence
   ↓
Analytics beneficial interest reference contract
   ↓
historical asset and project analysis
~~~

# Scalability

No semantic limit is imposed on eligible beneficial interest reference inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `SourceMissing`, `OwnershipUnverified`, `QuantityMismatch`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SubjectId`, `Scope`, `SourceRevision`, `LifecycleState`, `MeasureUnit`, `Currency`, `AsOf`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** Ten dispatched units include seven accepted. Inventory analytics records 7 qualified accepted and 3 pending, not 10 accepted; no stock or journal is written. Verify the beneficial interest reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
