# Ownership

This file owns the correlation reference contract for Analytics `diagnostic`. Planned target `src/diagnostic/correlation_reference.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 1005.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

A comparison requires comparable scale, period, currency and grain. Distinguish descriptive association, alternative hypotheses and verified causal explanation. Reconciliation must account for interactions and unexplained residual, not hide them. Report an association with population and method evidence; it is not causal attribution, nor a qualified independent recommendation.

Reference correlation as association evidence only, with its metric pair and evaluation window.

# Integration

```text
qualified actuals and comparable baselines
   ↓
correlation reference
   ↓
analyst review and source owners
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible correlation reference inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `BaselineIncompatible`, `InsufficientEvidence`, `ResidualUnresolved`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `MetricId`, `BaselineSnapshot`, `ActualSnapshot`, `Currency`, `MethodEdition`, `Delta`, `Residual`, `HypothesisStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): For correlated signals with no causal evidence in a USD 30 variance, leave the USD 10 residual unresolved and emit no causal attribution.

Apply [E](../../ANALYTICS-ACCEPTANCE-151.md#e) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
