# Ownership

This file owns the expected claims contract for Analytics `actuarial_integration/insurance`. Planned target `src/actuarial_integration/insurance/expected_claims.rs` appears in the [pinned master](../../../ANALYTICS-DESIGN.md) at source line 1987.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Delegate pure calculations. Require method, input evidence and domain applicability; preserve owner-qualified assumptions and uncertainty. A legacy scalar or signal cannot grant claims, pension funding, regulatory clearance or risk approval. Keep expected claims attached to the exact qualified actuarial integration / insurance record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable.

A forecast and observed claims are independently sourced even if a report joins them.

# Integration

```text
registered calculation, Statistics, Actuarial and Risk owners
   ↓
expected claims
   ↓
qualified methodological output and interpretation
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible expected claims inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MethodUnsupported`, `UnqualifiedInputs`, `IntervalUnavailable`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `OwnerRef`, `MethodEdition`, `PopulationSnapshot`, `AssumptionVersion`, `Currency`, `Uncertainty`, `ConfidenceStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): Join forecast USD 120 to explicitly observed claims USD 0 and then to absent observations; output zero only for the former.

Apply [M](../../../ANALYTICS-ACCEPTANCE-151.md#m) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
