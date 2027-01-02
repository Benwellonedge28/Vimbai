<!-- Accounting capital or revenue contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed Accounting contract for `src/expenses/capital_or_revenue.rs`, listed in the pinned design. Route present consumption to expense and capital candidates to Assets policy qualification without dual recognition. No implementation file exists at the verified revision. expenses.rs: The expense creator builds a receipt and its journal lines, using atomic posting with receipt on capable stores; the compatibility path writes journal first and links the expense record afterwards.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability; no external dispatch, physical control, or financial effect.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ExpenseId, ExpenseRevision, ServiceDate, Money, AllocationRevision`. Route present consumption to expense and capital candidates to Assets policy qualification without dual recognition. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

# Integration

~~~text
Approved expense or reimbursement facts
   ↓
Accounting capital or revenue contract
   ↓
Accounting expense intent or exception review
~~~

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `expenses/capital_or_revenue`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Missing allocation inputs; obsolete chart mapping; unverified settlement. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ExpenseId, ExpenseRevision, ServiceDate, Money, AllocationRevision`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

**Proposed; NotRun.** **Expenses / NotRun.** A USD 90 future-benefit component and USD 30 current-consumption component of the same qualified charge must not both be expensed. An unverified reimbursement payment leaves the approved liability outstanding. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped capital or revenue evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `expenses/capital_or_revenue.rs`. Tested by `nothing_is_both_expense_and_asset`.
