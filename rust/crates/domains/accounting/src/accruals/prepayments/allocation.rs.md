<!-- Accounting allocation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed Accounting contract for `src/accruals/prepayments/allocation.rs`, listed in the pinned design. Partition approved cost over the stated benefit basis; assign residual by declared currency rounding policy so slices sum exactly to original cost. No implementation file exists at the verified revision. accruals.rs: Record-accrual uses an ACR reference built from period and expense account; the atomic receipt route returns through the posting receipt, while the compatibility route writes the journal before its subsidiary record.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability; no external dispatch, physical control, or financial effect.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ObligationId, ServiceWindow, EstimateRevision, Money, MatchId`. Partition approved cost over the stated benefit basis; assign residual by declared currency rounding policy so slices sum exactly to original cost. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

# Integration

~~~text
Qualified incurred-cost and performance evidence
   ↓
Accounting allocation contract
   ↓
Accounting journal intent or accrual read view
~~~

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `accruals/prepayments/allocation`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Missing service evidence; unrelated actual bill; unknown original posting. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ObligationId, ServiceWindow, EstimateRevision, Money, MatchId`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

**Proposed; NotRun.** **Accruals / NotRun.** A USD 100 service estimate is posted, then an approved USD 120 bill matches it. Reverse USD 100 once, retain the original posted estimate and the USD 120 bill, and show USD 20 variance. Lost reversal reply does not cause another posting. Separate synthetic fixture: Compare an explicit exact zero allocation from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.

## As built, 2027-01-02

Built in `accruals/prepayments/allocation.rs`. Tested by `slices_add_back_exactly`.
