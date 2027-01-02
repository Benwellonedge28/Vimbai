<!-- Integrity requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed Accounting contract for `src/periods/close/integrity_requirements.rs`, listed in the [pinned design](../../../ACCOUNTING-DESIGN.md). Confirm balance, book scope, period bounds and last included authoritative sequence; locally balanced requests are not committed. No implementation file exists at the verified revision. [year_end_close.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/year_end_close.rs): Close-year reads posted activity, emits a YEC reference keyed by year, posts closing lines and then remembers a separate year-end record. The pinned owner design declares `src/periods/close/integrity_requirements.rs` at line 893.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `PeriodId, LedgerCut, CloseIntentId, ApprovalRevision, OpeningCut`. Confirm balance, book scope, period bounds and last included authoritative sequence; locally balanced requests are not committed. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

# Integration

~~~text
Approved fiscal calendar and coherent posted-activity cut
   ↓
Integrity requirements
   ↓
Close coordinator, Ledger Services or opening balance validation
~~~

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `periods/close/integrity_requirements`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Unresolved submit; stale approval; missing opening evidence. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `PeriodId, LedgerCut, CloseIntentId, ApprovalRevision, OpeningCut`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

**Proposed; NotRun.** Periods  /  NotRun. USD 1,000 posted income and USD 300 posted expense yield USD 700 net to retained earnings under the fixture policy. Simulate loss of reply after commit: find the original journal, verify reconciled opening evidence, and never issue a second close. For integrity requirements, run the following synthetic assertion without contacting real owners or providers: Give two revisions identical totals but different qualified source rows. Replay the original cut without mixing rows from the newer cut.

## As built, 2027-01-02

Built in `periods/close/integrity_requirements.rs`. Tested by `a_balanced_request_is_not_a_commitment`.
