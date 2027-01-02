# Ownership

This file owns the proposed Accounting contract for `src/cost_accounting/methods/standard_costing.rs`, listed in the [pinned design](../../../ACCOUNTING-DESIGN.md). Apply approved period standards by effective revision; report actual costs and variances separately.

No implementation file exists at the verified revision.

Exact planned placement: [pinned master](../../../ACCOUNTING-DESIGN.md) at source line 1174; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `PoolId, CostObjectId, MethodRevision, DriverQuantity, Money`. Apply approved period standards by effective revision; report actual costs and variances separately. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Keep the given standard-result edition and actual-result edition as separate references; a later revised standard cannot overwrite historical comparison metadata.

# Integration

```text
Qualified Costing facts and accepted ledger postings
   ↓
Accounting cost_accounting/methods/standard_costing
   ↓
Accounting cost allocation or variance view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `cost_accounting/methods/standard_costing`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Incomparable driver units; zero divisor; mixed currency or cutoff. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `PoolId, CostObjectId, MethodRevision, DriverQuantity, Money`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): Toy source report contains standard edition S1 USD10 and actual A1 USD12; publish no new calculations, retain S1 and A1 after S2 arrives.

Use the [ACC104-04 acceptance case](../../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-04) for the end-to-end boundary. Add module-level checks for this specific rule: Apply approved period standards by effective revision; report actual costs and variances separately. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.


## Reconciled prior alias requirements (design only; NotRun)

<!-- Accounting standard costing contract; planned design only, no implementation claimed. -->

## Ownership

This file owns the standard costing contract for Accounting `cost_accounting/methods`. The planned target `src/cost_accounting/methods/standard_costing.rs` appears in the pinned master at source line 1174.

## Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment; no external dispatch, physical control, or financial effect.

## Invariants

Costing owns attribution results and Calculations owns formulas. Accounting qualifies expense meaning, recognition and period without recomputing another cost engine. Preserve source, residual and exact amounts; no posted status without receipt. Keep standard costing attached to the named cost_accounting / methods record and its scoped validity; distinguish missing, requested, accepted and independently verified.

## Integration

~~~text
approved Costing evidence and Accounting policy
   ↓
Accounting standard costing contract
   ↓
recognized expense and reporting projections
~~~

## Scalability

No semantic limit is imposed on eligible standard costing work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

## Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

## Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

## Errors

Return `BasisMissing`, `UnreconciledAmount`, `RecognitionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

## Serialization

Version `CostObjectId`, `SourceRef`, `Currency`, `MethodEdition`, `AccountingBasis`, `Amount`, `Unassigned`, `PostingReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

## Testing

**Proposed; NotRun.** A USD 100 pool has USD 80 evidenced allocations and USD 20 unassigned. Preserve all amounts and do not recognize a fabricated USD 20 allocation. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for standard costing from another Book or owner revision. The current standard costing evidence must not qualify, even with equal values; neither record is rewritten.

## As built, 2027-01-02

Built in `cost_accounting/methods/standard_costing.rs`. Tested by `actual_and_variance_are_separate`.
