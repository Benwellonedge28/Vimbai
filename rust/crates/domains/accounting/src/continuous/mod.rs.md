# Ownership

This file owns the proposed Accounting contract for `src/continuous/mod.rs`, listed in the [pinned design](../../ACCOUNTING-DESIGN.md). Separate scheduling, posting observation, snapshot coverage and read projection; never block provisional performance views merely because a period is open.

No implementation file exists at the verified revision.


Exact planned placement: [pinned master](../../ACCOUNTING-DESIGN.md) at source line 676; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `BookScope, FactRevision, PolicyRevision, LedgerCut, ProjectionRevision`. Separate scheduling, posting observation, snapshot coverage and read projection; never block provisional performance views merely because a period is open. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Open reporting periods may produce provisional views, while completeness and ledger qualification remain separately recorded. Explicit child contracts: `commit_observer.rs`, `completeness.rs`, `consistency/mod.rs`, `coordinator.rs`, `dependency_resolution.rs`, `pending_obligations.rs`, `processing_status.rs`, `projections/mod.rs`, `revision.rs`, `schedules/mod.rs`, `transaction_lifecycle.rs`.

# Integration

```text
Accounting facts, schedule evidence and verified ledger receipts
   ↓
Accounting continuous/mod
   ↓
Reporting projection or accounting work queue
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `continuous/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Mixed revisions; stale cut; unverified receipt; coverage gap. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `BookScope, FactRevision, PolicyRevision, LedgerCut, ProjectionRevision`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific acceptance (NotRun): The same synthetic open period cut contains two qualified receipts and one pending occurrence. Show provisional two-record projection, 1 pending, and no final publication.

Use the [ACC104-08 acceptance case](../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-08) for the end-to-end boundary. Add module-level checks for this specific rule: Separate scheduling, posting observation, snapshot coverage and read projection; never block provisional performance views merely because a period is open. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.

## As built, 2027-01-02

Built in `continuous.rs`. Tested by `an_open_period_gives_a_provisional_view`.
