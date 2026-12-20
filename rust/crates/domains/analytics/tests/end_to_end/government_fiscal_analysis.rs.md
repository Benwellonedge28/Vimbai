<!-- Government Fiscal Analysis; planned design only, no implementation claimed. -->

# Ownership

This file owns the government fiscal analysis fixture for Analytics `tests/end_to_end`. Planned target `tests/end_to_end/government_fiscal_analysis.rs` appears in the [pinned master](../../ANALYTICS-DESIGN.md) at source line 3837. The pinned owner design declares `tests/end_to_end/government_fiscal_analysis.rs` at line 3837.

# Does not own

This file does not own authoritative data mutations, Accounting treatment, Ledger postings, payment or settlement, access grants, report issue state, or reusable mathematics owned by Common, Calculations, Statistics, Actuarial or Valuation.

# Invariants

Qualify denominator, source, time basis and scope for the named metric. Respect sector evidence and approved disclosure; role eligibility and data access are distinct. Missing sector data is not measured zero, and recommendations are not a legal or accounting determination. Use scoped synthetic fixtures for government fiscal analysis; record authorized query, complete baseline, exact expected value and a negative case. Assertions must distinguish NotRun, Empty, Partial and verified zero where relevant.

# Integration

~~~text
qualified operational or sector evidence
   ↓
Government Fiscal Analysis
   ↓
scoped measurements and reviewers
~~~

# Scalability

No semantic limit is imposed on eligible government fiscal analysis inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `SourceUnavailable`, `PopulationMismatch`, `ScopeRestricted`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `SubjectRef`, `PopulationRef`, `MetricEdition`, `Unit`, `Period`, `SourceEvidence`, `DisclosureStatus`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Two time periods use different eligible cohorts; do not publish a growth comparison until comparable cohorts are defined. A missing meter reading is unresolved even when other sites report zero. For the government fiscal analysis boundary, assert the named invariant without changing owner state; record missing coverage separately.
