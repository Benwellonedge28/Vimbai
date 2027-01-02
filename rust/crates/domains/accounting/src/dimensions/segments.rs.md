# Ownership

This file owns the proposed Accounting contract for `src/dimensions/segments.rs`, listed in the [pinned design](../../ACCOUNTING-DESIGN.md). Keep effective segment partitions and eliminations traceable; cross-segment reporting cannot mutate child ledgers.

No implementation file exists at the verified revision.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1185; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `DimensionKind, MemberId, MappingRevision, EffectiveDate, Money`. Keep effective segment partitions and eliminations traceable; cross-segment reporting cannot mutate child ledgers. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Segment descriptor stores the exact classification version and original member source references so renamed or merged segments do not rewrite historical data.

# Integration

```text
Effective dimension records and accepted accounting amounts
   ↓
Accounting dimensions/segments
   ↓
Ledger intent attributes or reporting dimension view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `dimensions/segments`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Ambiguous map; cross-scope membership; duplicate parent aggregation. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `DimensionKind, MemberId, MappingRevision, EffectiveDate, Money`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): An earlier report R1 references segment G1 edition 2 and later label edition 3; re-read R1 with G1 edition 2.

Use the [ACC104-05 acceptance case](../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-05) for the end-to-end boundary. Add module-level checks for this specific rule: Keep effective segment partitions and eliminations traceable; cross-segment reporting cannot mutate child ledgers. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.


## Reconciled prior alias requirements (design only; NotRun)

<!-- Accounting segments contract; planned design only, no implementation claimed. -->

## Ownership

This file owns the segments contract for Accounting `dimensions`. The planned target `src/dimensions/segments.rs` appears in the pinned master at source line 1185.

## Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment; no external dispatch, physical control, or financial effect.

## Invariants

Costing owns attribution results and Calculations owns formulas. Accounting qualifies expense meaning, recognition and period without recomputing another cost engine. Preserve source, residual and exact amounts; no posted status without receipt. Keep segments attached to the named dimensions record and its scoped validity; distinguish missing, requested, accepted and independently verified.

## Integration

~~~text
approved Costing evidence and Accounting policy
   ↓
Accounting segments contract
   ↓
recognized expense and reporting projections
~~~

## Scalability

No semantic limit is imposed on eligible segments work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

## Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

## Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

## Errors

Return `BasisMissing`, `UnreconciledAmount`, `RecognitionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

## Serialization

Version `CostObjectId`, `SourceRef`, `Currency`, `MethodEdition`, `AccountingBasis`, `Amount`, `Unassigned`, `PostingReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

## Testing

**Proposed; NotRun.** A USD 100 pool has USD 80 evidenced allocations and USD 20 unassigned. Preserve all amounts and do not recognize a fabricated USD 20 allocation. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for segments from another Book or owner revision. The current segments evidence must not qualify, even with equal values; neither record is rewritten.

## As built, 2027-01-02

Built in `dimensions/segments.rs`. Tested by `eliminations_come_off_the_total_not_the_children`.
