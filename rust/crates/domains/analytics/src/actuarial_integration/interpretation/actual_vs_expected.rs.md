# Ownership

This file owns the actual vs expected contract for Analytics `actuarial_integration/interpretation`. Planned target `src/actuarial_integration/interpretation/actual_vs_expected.rs` appears in the [pinned master](../../../ANALYTICS-DESIGN.md) at source line 2010.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Delegate pure calculations. Require method, input evidence and domain applicability; preserve owner-qualified assumptions and uncertainty. A legacy scalar or signal cannot grant claims, pension funding, regulatory clearance or risk approval. Keep actual vs expected attached to the exact qualified actuarial integration / interpretation record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable.

A difference qualifies only when actual and expected share basis and period and both are present.

# Integration

```text
registered calculation, Statistics, Actuarial and Risk owners
   ↓
actual vs expected
   ↓
qualified methodological output and interpretation
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible actual vs expected inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MethodUnsupported`, `UnqualifiedInputs`, `IntervalUnavailable`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OwnerRef`, `MethodEdition`, `PopulationSnapshot`, `AssumptionVersion`, `Currency`, `Uncertainty`, `ConfidenceStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): Actual 0 and expected 0.04 on the same basis produce -0.04; absent actual yields no difference.

Apply [M](../../../ANALYTICS-ACCEPTANCE-151.md#m) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
