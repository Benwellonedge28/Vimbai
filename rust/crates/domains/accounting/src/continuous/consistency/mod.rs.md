# Ownership

This file owns the proposed Accounting contract for `src/continuous/consistency/mod.rs`, listed in the [pinned design](../../../ACCOUNTING-DESIGN.md). Qualify cuts for coherent report use without turning an incomplete projection into ledger truth.

No implementation file exists at the verified revision.


Exact planned placement: [pinned master](../../../ACCOUNTING-DESIGN.md) at source line 702; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `BookScope, FactRevision, PolicyRevision, LedgerCut, ProjectionRevision`. Qualify cuts for coherent report use without turning an incomplete projection into ledger truth. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: A coherent cut binds ledger revision, policy revision and coverage separately; all required components must align before final view status. Explicit child contracts: `completeness_checks.rs`, `revision_barriers.rs`, `snapshot_alignment.rs`, `stale_detection.rs`.

# Integration

```text
Accounting facts, schedule evidence and verified ledger receipts
   ↓
Accounting continuous/consistency/mod
   ↓
Reporting projection or accounting work queue
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `continuous/consistency/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Mixed revisions; stale cut; unverified receipt; coverage gap. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `BookScope, FactRevision, PolicyRevision, LedgerCut, ProjectionRevision`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific acceptance (NotRun): Given synthetic cut C1 ledger L1 policy P1 complete and C2 ledger L1 policy P2 complete with identical totals, a mixed report view is flagged revision mismatch and not final.

Use the [ACC104-08 acceptance case](../../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-08) for the end-to-end boundary. Add module-level checks for this specific rule: Qualify cuts for coherent report use without turning an incomplete projection into ledger truth. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.

## As built, 2027-01-02

Built in `continuous/consistency.rs`. Tested by `mixed_revisions_are_not_final_even_with_equal_totals`.
