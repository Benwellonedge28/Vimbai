<!-- Accounting reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed Accounting contract for `src/continuous/projections/reconciliation.rs`, listed in the pinned design. Compare projected values to independently fetched qualified totals and retain a classified variance with source links. No implementation file exists at the verified revision.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability; no external dispatch, physical control, or financial effect.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `BookScope, FactRevision, PolicyRevision, LedgerCut, ProjectionRevision`. Compare projected values to independently fetched qualified totals and retain a classified variance with source links. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

# Integration

~~~text
Accounting facts, schedule evidence and verified ledger receipts
   ↓
Accounting reconciliation contract
   ↓
Reporting projection or accounting work queue
~~~

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `continuous/projections/reconciliation`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Mixed revisions; stale cut; unverified receipt; coverage gap. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `BookScope, FactRevision, PolicyRevision, LedgerCut, ProjectionRevision`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

**Proposed; NotRun.** **Continuous / NotRun.** Two cuts differ in ledger or policy revision. Reject final publication on mixed evidence even when net income coincides. Replay the same qualified event twice and expose one projected financial effect. Separate synthetic fixture: Replay the same authorised reconciliation input after an interrupted response and retain the original result if complete. A reused operation ID tied to a changed scope/revision must not overwrite the preceding result.

## As built, 2027-01-02

Built in `continuous/projections/reconciliation.rs`. Tested by `the_same_total_from_the_wrong_source_is_flagged`.
