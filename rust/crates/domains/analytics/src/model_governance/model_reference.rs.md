# Ownership

This file owns the model reference contract for Analytics `model_governance`. Planned target `src/model_governance/model_reference.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 2901.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Freeze training/inference cutoff and model approval. No future observation may inform a historic evaluation. Do not present model prediction or sensitivity output as a measured outcome, verified cash balance or authority to act. Bind the model reference to the qualified owner and exact immutable revision. It can explain a result but cannot promote an unknown source, grant access or perform a business effect.

A published prediction keeps the selected model revision and historical evidence cutoff.

# Integration

```text
approved model and as-of observations
   ↓
model reference
   ↓
scenario, prediction and human review
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible model reference inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ModelUnqualified`, `LookAheadDetected`, `IntervalUnavailable`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `ScenarioId`, `TrainingCutoff`, `ModelEdition`, `InputSnapshot`, `AssumptionRef`, `Prediction`, `Interval`, `Status`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): Pin v3 and May 31, add a June reading and activate v4; the May snapshot still references v3 and excludes the June reading.

Apply [F](../../ANALYTICS-ACCEPTANCE-151.md#f) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
