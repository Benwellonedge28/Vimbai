# Ownership

This file owns the proposed Accounting contract for `src/continuous/projections/mod.rs`, listed in the [pinned design](../../../ACCOUNTING-DESIGN.md). Expose projections as disposable read models, not replacement sources for financial journals.

No implementation file exists at the verified revision.


Exact planned placement: [pinned master](../../../ACCOUNTING-DESIGN.md) at source line 694; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `BookScope, FactRevision, PolicyRevision, LedgerCut, ProjectionRevision`. Expose projections as disposable read models, not replacement sources for financial journals. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Rebuilt projections reconcile original evidence IDs, not simply balancing totals; invalidated views cannot replace journal truth. Explicit child contracts: `checkpoints.rs`, `coordinator.rs`, `historical_rebuild.rs`, `incremental_updates.rs`, `invalidation.rs`, `reconciliation.rs`.

# Integration

```text
Accounting facts, schedule evidence and verified ledger receipts
   ↓
Accounting continuous/projections/mod
   ↓
Reporting projection or accounting work queue
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `continuous/projections/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Mixed revisions; stale cut; unverified receipt; coverage gap. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `BookScope, FactRevision, PolicyRevision, LedgerCut, ProjectionRevision`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific acceptance (NotRun): A projection rebuild returns USD20 totals from source J2 instead of expected J1 USD20. Reconciliation flags mismatched source IDs and does not qualify projection as complete.

Use the [ACC104-08 acceptance case](../../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-08) for the end-to-end boundary. Add module-level checks for this specific rule: Expose projections as disposable read models, not replacement sources for financial journals. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.

## As built, 2027-01-02

Built in `continuous/projections.rs`. Tested by `a_projection_is_not_a_source`.
