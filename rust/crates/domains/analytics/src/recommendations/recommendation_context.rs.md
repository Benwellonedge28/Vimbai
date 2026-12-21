# Ownership

This file owns the recommendation context contract for Analytics `recommendations`. Planned target `src/recommendations/recommendation_context.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at pinned source line 2643.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Recommendations and signals remain inert; no execution capability, arbitrary remote action, or autonomous live changes. A target, observed value, missed data and independently accepted action remain distinguishable. Keep recommendation context attached to the exact qualified recommendations record. Preserve its declared source, time basis and whether it is observed, assumed, derived or unavailable.

Bind recommendation context to frozen data, reporting cutoff, Book and compatible methodology. Context does not widen authority.

# Integration

```text
qualified metric results and approved decision constraints
   ↓
recommendation context
   ↓
independent authorized decision owners
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible recommendation context inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `ConstraintUnknown`, `InsufficientEvidence`, `StaleResult`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `DecisionId`, `ResultSnapshot`, `AssumptionSet`, `ConstraintRef`, `RecommendationStatus`, `EvidenceRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): Attempt to replay a prior-month recommendation after an observed month-end correction; retrieve the old scoped context unchanged, and create a new context for revised analysis.

Original acceptance context: Apply [G](../../ANALYTICS-ACCEPTANCE-151.md#g) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
