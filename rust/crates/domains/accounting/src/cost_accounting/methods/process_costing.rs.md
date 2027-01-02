# Ownership

This file owns the proposed Accounting contract for `src/cost_accounting/methods/process_costing.rs`, listed in the [pinned design](../../../ACCOUNTING-DESIGN.md). Use production-stage units and approved completion fractions; preserve reconciliation of opening, input, transferred and ending costs.

No implementation file exists at the verified revision.

Exact planned placement: [pinned master](../../../ACCOUNTING-DESIGN.md) at source line 1172; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `PoolId, CostObjectId, MethodRevision, DriverQuantity, Money`. Use production-stage units and approved completion fractions; preserve reconciliation of opening, input, transferred and ending costs. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: A purely administrative cost result reference preserves its supplied process-record identity and period edition without providing production or calculation instructions.

# Integration

```text
Qualified Costing facts and accepted ledger postings
   ↓
Accounting cost_accounting/methods/process_costing
   ↓
Accounting cost allocation or variance view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `cost_accounting/methods/process_costing`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Incomparable driver units; zero divisor; mixed currency or cutoff. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `PoolId, CostObjectId, MethodRevision, DriverQuantity, Money`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): Dummy report R1 for clerical process record P1 period 2 remains linked to P1 and period 2 after a new report R2 period 3 appears.

Use the [ACC104-04 acceptance case](../../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-04) for the end-to-end boundary. Add module-level checks for this specific rule: Use production-stage units and approved completion fractions; preserve reconciliation of opening, input, transferred and ending costs. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.


## Reconciled prior alias requirements (design only; NotRun)

<!-- Accounting process costing contract; planned design only, no implementation claimed. -->

## Ownership

This file owns the process costing contract for Accounting `cost_accounting/methods`. The planned target `src/cost_accounting/methods/process_costing.rs` appears in the pinned master at source line 1172.

## Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment; no external dispatch, physical control, or financial effect.

## Invariants

Costing owns attribution results and Calculations owns formulas. Accounting qualifies expense meaning, recognition and period without recomputing another cost engine. Preserve source, residual and exact amounts; no posted status without receipt. Keep process costing attached to the named cost_accounting / methods record and its scoped validity; distinguish missing, requested, accepted and independently verified.

## Integration

~~~text
approved Costing evidence and Accounting policy
   ↓
Accounting process costing contract
   ↓
recognized expense and reporting projections
~~~

## Scalability

No semantic limit is imposed on eligible process costing work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

## Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

## Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

## Errors

Return `BasisMissing`, `UnreconciledAmount`, `RecognitionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

## Serialization

Version `CostObjectId`, `SourceRef`, `Currency`, `MethodEdition`, `AccountingBasis`, `Amount`, `Unassigned`, `PostingReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

## Testing

**Proposed; NotRun.** A USD 100 pool has USD 80 evidenced allocations and USD 20 unassigned. Preserve all amounts and do not recognize a fabricated USD 20 allocation. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for process costing from another Book or owner revision. The current process costing evidence must not qualify, even with equal values; neither record is rewritten.

## As built, 2027-01-02

Built in `cost_accounting/methods/process_costing.rs`. Tested by `costs_in_equal_costs_out`.
