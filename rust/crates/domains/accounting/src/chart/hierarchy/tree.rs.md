## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`make_group`, `change_group`, `place_account`, `remove` and `groups_on`. A group has a code, a name and at most one group above it, each from a day; a change ends the old row and starts a new one, so earlier days read as they were. An account is in one group at a time. Every change is checked on its first day and on every later day that something else changes, and refused whole if any day would break.

| Rule | Where it is tested |
| --- | --- |
| A group cannot sit under itself or under a group below it | `a_group_cannot_sit_under_itself_or_under_a_group_below_it` in `tests.rs` |
| Two groups cannot share a code on the same day | `two_groups_cannot_share_a_code_on_the_same_day` in `tests.rs` |
| A rename from a day leaves earlier days as they were | `a_rename_from_a_day_leaves_earlier_days_as_they_were` in `tests.rs` |
| An account moves between groups on a day and is in one at a time | `an_account_moves_between_groups_on_a_day_and_is_in_one_at_a_time` in `tests.rs` |
| An account the Book does not hold, or a group it does not have, is refused | `an_account_the_book_does_not_hold_or_a_group_it_does_not_have_is_refused` in `tests.rs` |
| A group that still holds something is not removed | `a_group_that_still_holds_something_is_not_removed` in `tests.rs` |
| Over HTTP, a loop is refused with 422 and another Book sees none of the groups | `a_bookkeeper_groups_accounts_and_reads_the_totals` in `rust/apps/api-server/tests/account_groups_http.rs` |

<!-- Accounting tree contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed Accounting contract for `src/chart/hierarchy/tree.rs`, listed in the pinned design. Support deterministic parent-before-child traversal with stable tie-breaks; no recursive stack proportional to hierarchy depth. No implementation file exists at the verified revision.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability; no external dispatch, physical control, or financial effect.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Support deterministic parent-before-child traversal with stable tie-breaks; no recursive stack proportional to hierarchy depth. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

# Integration

~~~text
Authorized Book chart edits and mapped account usage
   ↓
Accounting tree contract
   ↓
Accounting account resolver or chart read view
~~~

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `chart/hierarchy/tree`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Cycle; historical-use unknown; conflicting code or revision. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

**Proposed; NotRun.** **Chart / NotRun.** If B is already beneath A, moving A beneath B at the same revision is rejected without modifying either account. Archiving an account with posted history removes it from new selection but preserves its lookup. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped tree evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
