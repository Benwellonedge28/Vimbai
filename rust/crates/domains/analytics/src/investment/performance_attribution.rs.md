# Ownership

This file owns the performance attribution contract for Analytics `investment`. Planned target `src/investment/performance_attribution.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at pinned source line 1826.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Lifecycle and currency effects inherit owner facts. Quoted valuation is not sale, control transfer, settled cash or recognized gain. Physical, accepted, incurred, forecast and posted figures are separate states. Keep performance attribution attached to the exact qualified investment record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable.

Separate contribution categories with compatible arithmetic basis and check reconciliation to declared attributable total; unknown component remains unknown.

# Integration

```text
qualified record owners and inventory/valuation evidence
   ↓
performance attribution
   ↓
historical asset and project analysis
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible performance attribution inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `SourceMissing`, `OwnershipUnverified`, `QuantityMismatch`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SubjectId`, `Scope`, `SourceRevision`, `LifecycleState`, `MeasureUnit`, `Currency`, `AsOf`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): Given two synthetic attributable contributions of +2 and -1 percentage points, obtain +1 point attributable effect. An unknown third mandatory category blocks full attribution.

Original acceptance context: Apply [K](../../ANALYTICS-ACCEPTANCE-151.md#k) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
