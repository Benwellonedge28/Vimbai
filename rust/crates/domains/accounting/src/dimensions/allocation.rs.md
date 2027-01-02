# Ownership

This file owns the proposed Accounting contract for `src/dimensions/allocation.rs`, listed in the [pinned design](../../ACCOUNTING-DESIGN.md). Split one qualified amount by validated exact shares; residual destination and rounding basis are explicit.

No implementation file exists at the verified revision.

Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 1188; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `DimensionKind, MemberId, MappingRevision, EffectiveDate, Money`. Split one qualified amount by validated exact shares; residual destination and rounding basis are explicit. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: A supplied classification allocation retains source record identity, target dimension references and result edition separately from posting.

# Integration

```text
Effective dimension records and accepted accounting amounts
   ↓
Accounting dimensions/allocation
   ↓
Ledger intent attributes or reporting dimension view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `dimensions/allocation`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Ambiguous map; cross-scope membership; duplicate parent aggregation. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `DimensionKind, MemberId, MappingRevision, EffectiveDate, Money`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): Toy record S1 has allocation descriptor L2 listing two department IDs; read S1 and both dimension IDs with no ledger receipt claimed.

Use the [ACC104-05 acceptance case](../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-05) for the end-to-end boundary. Add module-level checks for this specific rule: Split one qualified amount by validated exact shares; residual destination and rounding basis are explicit. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.

## As built, 2027-01-02

Built in `dimensions/allocation.rs`. Tested by `the_named_member_takes_the_residual`.
