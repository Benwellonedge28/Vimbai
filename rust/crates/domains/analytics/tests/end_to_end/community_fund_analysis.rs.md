# Ownership

This file owns the community fund analysis fixture for Analytics `tests/end_to_end`. Planned target `tests/end_to_end/community_fund_analysis.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 3831.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Qualify denominator, source, time basis and scope for the named metric. Respect sector evidence and approved disclosure; role eligibility and data access are distinct. Missing sector data is not measured zero, and recommendations are not a legal or accounting determination. Use scoped synthetic fixtures for community fund analysis; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

Growth comparisons distinguish comparable eligible fund cohorts from changes in programme participation.

# Integration

```text
qualified operational or sector evidence
   ↓
community fund analysis
   ↓
scoped measurements and reviewers
```

Read only qualified evidence, retain original owner references, and return a result whose completeness and limitations can be checked by the consumer.

# Scalability

No semantic limit is imposed on eligible community fund analysis inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `SourceUnavailable`, `PopulationMismatch`, `ScopeRestricted`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SubjectRef`, `PopulationRef`, `MetricEdition`, `Unit`, `Period`, `SourceEvidence`, `DisclosureStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

File-specific proposed acceptance (NotRun): Add a newly eligible programme in period two, assert no aggregate growth until matched cohorts are chosen, then verify the common-cohort total.

Apply [L](../../ANALYTICS-ACCEPTANCE-151.md#l) and the named invariant. Compare exact scoped values, independent evidence and completeness status; **NotRun** for this planned target.
