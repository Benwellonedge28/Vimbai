<!-- Accounting retry classification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed Accounting contract for `src/reliability/retry_classification.rs`, listed in the pinned design. Retry transient precommit errors only when known safe; ambiguous submit triggers lookup, conflict and unsupported policy require resolution. No implementation file exists at the verified revision.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability; no external dispatch, physical control, or financial effect.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `OperationId, EffectKind, InputRevision, Outcome, RetryClass`. Retry transient precommit errors only when known safe; ambiguous submit triggers lookup, conflict and unsupported policy require resolution. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

# Integration

~~~text
Durable receipts, policy decisions and source evidence
   ↓
Accounting retry classification contract
   ↓
Accounting workflow recovery or permitted manual review
~~~

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `reliability/retry_classification`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Unknown receipt; incompatible request; mismatched restored source link. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `OperationId, EffectKind, InputRevision, Outcome, RetryClass`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

**Proposed; NotRun.** **Reliability / NotRun.** Restore identical totals with different source-to-receipt links. Block activation until correct links and original postings reconcile. Never treat amount equality as verified identity. Separate synthetic fixture: Replay the same authorised retry classification input after an interrupted response and retain the original result if complete. A reused operation ID tied to a changed scope/revision must not overwrite the preceding result.

## As built, 2027-01-02

Built in `reliability/retry_classification.rs`. Tested by `an_ambiguous_submit_is_looked_up_not_retried`.
