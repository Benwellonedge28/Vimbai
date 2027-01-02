# Ownership

This file owns the proposed Accounting contract for `src/dimensions/departments.rs`, listed in the [pinned design](../../ACCOUNTING-DESIGN.md). Resolve a department through the organization authority and preserve history across renames and splits.

No implementation file exists at the verified revision.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1183; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `DimensionKind, MemberId, MappingRevision, EffectiveDate, Money`. Resolve a department through the organization authority and preserve history across renames and splits. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Historical department references stay tied to the original organizational edition rather than current display name.

# Integration

```text
Effective dimension records and accepted accounting amounts
   ↓
Accounting dimensions/departments
   ↓
Ledger intent attributes or reporting dimension view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `dimensions/departments`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Ambiguous map; cross-scope membership; duplicate parent aggregation. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `DimensionKind, MemberId, MappingRevision, EffectiveDate, Money`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): Toy entry E1 references department D1 edition 4; department renamed at edition 5, but E1 still returns D1 edition 4.

Use the [ACC104-05 acceptance case](../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-05) for the end-to-end boundary. Add module-level checks for this specific rule: Resolve a department through the organization authority and preserve history across renames and splits. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.


## Reconciled prior alias requirements (design only; NotRun)

<!-- Accounting departments contract; planned design only, no implementation claimed. -->

## Ownership

This file owns the departments contract for Accounting `dimensions`. The planned target `src/dimensions/departments.rs` appears in the pinned master at source line 1183.

## Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment; no external dispatch, physical control, or financial effect.

## Invariants

Costing owns attribution results and Calculations owns formulas. Accounting qualifies expense meaning, recognition and period without recomputing another cost engine. Preserve source, residual and exact amounts; no posted status without receipt. Keep departments attached to the named dimensions record and its scoped validity; distinguish missing, requested, accepted and independently verified.

## Integration

~~~text
approved Costing evidence and Accounting policy
   ↓
Accounting departments contract
   ↓
recognized expense and reporting projections
~~~

## Scalability

No semantic limit is imposed on eligible departments work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

## Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

## Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

## Errors

Return `BasisMissing`, `UnreconciledAmount`, `RecognitionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

## Serialization

Version `CostObjectId`, `SourceRef`, `Currency`, `MethodEdition`, `AccountingBasis`, `Amount`, `Unassigned`, `PostingReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

## Testing

**Proposed; NotRun.** A USD 100 pool has USD 80 evidenced allocations and USD 20 unassigned. Preserve all amounts and do not recognize a fabricated USD 20 allocation. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for departments from another Book or owner revision. The current departments evidence must not qualify, even with equal values; neither record is rewritten.

## As built, 2027-01-02

Built in `dimensions/departments.rs`. Tested by `an_entry_keeps_the_edition_it_referenced`.
