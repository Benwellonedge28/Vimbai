<!-- Accounting aggregation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the aggregation contract for Accounting `expenses`. The planned target `src/expenses/aggregation.rs` appears in the pinned master at source line 1189.

# Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment; no external dispatch, physical control, or financial effect.

# Invariants

Costing owns attribution results and Calculations owns formulas. Accounting qualifies expense meaning, recognition and period without recomputing another cost engine. Preserve source, residual and exact amounts; no posted status without receipt. Keep aggregation attached to the named expenses record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
approved Costing evidence and Accounting policy
   ↓
Accounting aggregation contract
   ↓
recognized expense and reporting projections
~~~

# Scalability

No semantic limit is imposed on eligible aggregation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisMissing`, `UnreconciledAmount`, `RecognitionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CostObjectId`, `SourceRef`, `Currency`, `MethodEdition`, `AccountingBasis`, `Amount`, `Unassigned`, `PostingReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A USD 100 pool has USD 80 evidenced allocations and USD 20 unassigned. Preserve all amounts and do not recognize a fabricated USD 20 allocation. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for aggregation from another Book or owner revision. The current aggregation evidence must not qualify, even with equal values; neither record is rewritten.

## As built, 2027-01-02

Built in `expenses/aggregation.rs`. Tested by `expenses_are_grouped_by_their_period`.
