<!-- Accounting opening validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed Accounting contract for `src/periods/year_end/opening_validation.rs`, listed in the pinned design. Validate permanent opening balances by account and currency against qualified ending balances, including zero and outstanding equivalent mapping. No implementation file exists at the verified revision. year_end_close.rs: Close-year reads posted activity, emits a YEC reference keyed by year, posts closing lines and then remembers a separate year-end record.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability; no external dispatch, physical control, or financial effect.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `PeriodId, LedgerCut, CloseIntentId, ApprovalRevision, OpeningCut`. Validate permanent opening balances by account and currency against qualified ending balances, including zero and outstanding equivalent mapping. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

# Integration

~~~text
Approved fiscal calendar and coherent posted-activity cut
   ↓
Accounting opening validation contract
   ↓
Close coordinator, Ledger Services or opening balance validation
~~~

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `periods/year_end/opening_validation`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Unresolved submit; stale approval; missing opening evidence. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `PeriodId, LedgerCut, CloseIntentId, ApprovalRevision, OpeningCut`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

**Proposed; NotRun.** **Periods / NotRun.** USD 1,000 posted income and USD 300 posted expense yield USD 700 net to retained earnings under the fixture policy. Simulate loss of reply after commit: find the original journal, verify reconciled opening evidence, and never issue a second close. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped opening validation evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `periods/year_end/opening_validation.rs`. Tested by `openings_match_closings_through_successors`.
