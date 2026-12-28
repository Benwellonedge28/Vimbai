## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`totals`: each group on a day with its own accounts and the debits, credits and net of every account in it or under it, from the trial balance on that day. An account is counted once in each group above it. Accounts in no group are listed apart, never put in one. A figure that cannot be read is an error, never a zero.

| Rule | Where it is tested |
| --- | --- |
| A group counts its own accounts and those of the groups under it once each | `a_group_counts_its_own_accounts_and_those_of_the_groups_under_it_once_each` in `tests.rs` |
| A Book without groups says so and lists every account apart | `a_book_without_groups_says_so_and_lists_every_account_apart` in `tests.rs` |

<!-- Accounting aggregation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed Accounting contract for `src/chart/hierarchy/aggregation.rs`, listed in the pinned design. Aggregate descendant balances once per snapshot under a single membership position at cutoff. No implementation file exists at the verified revision.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability; no external dispatch, physical control, or financial effect.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Aggregate descendant balances once per snapshot under a single membership position at cutoff. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

# Integration

~~~text
Authorized Book chart edits and mapped account usage
   ↓
Accounting aggregation contract
   ↓
Accounting account resolver or chart read view
~~~

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `chart/hierarchy/aggregation`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Cycle; historical-use unknown; conflicting code or revision. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

**Proposed; NotRun.** **Chart / NotRun.** If B is already beneath A, moving A beneath B at the same revision is rejected without modifying either account. Archiving an account with posted history removes it from new selection but preserves its lookup. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped aggregation evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
