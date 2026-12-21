# Ownership

This file owns the investment concentration contract for Analytics `investment`. Planned target `src/investment/investment_concentration.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at pinned source line 1825.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Lifecycle and currency effects inherit owner facts. Quoted valuation is not sale, control transfer, settled cash or recognized gain. Physical, accepted, incurred, forecast and posted figures are separate states. Investment concentration uses compatible unit/period/denominator evidence and a declared sign or direction convention. Incomplete input cannot become a numeric conclusion.

Measure holdings concentration on pinned eligible positions, common valuation basis and covered denominator. Missing holdings cannot become implicit zero.

# Integration

```text
qualified record owners and inventory/valuation evidence
   ↓
investment concentration
   ↓
historical asset and project analysis
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible investment concentration inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `SourceMissing`, `OwnershipUnverified`, `QuantityMismatch`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SubjectId`, `Scope`, `SourceRevision`, `LifecycleState`, `MeasureUnit`, `Currency`, `AsOf`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): With synthetic values USD60 and USD40, largest share is 60% under complete coverage. Remove second required valuation and report coverage incomplete, not 100% qualified concentration.

Original acceptance context: Apply [K](../../ANALYTICS-ACCEPTANCE-151.md#k) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
