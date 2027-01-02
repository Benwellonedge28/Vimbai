# Ownership

This file owns the proposed Accounting contract for `src/accruals/lifecycle/mod.rs`, listed in the [pinned design](../../../ACCOUNTING-DESIGN.md). Coordinate legal transitions by expected schedule revision; reject concurrent transitions without silently overwriting evidence.

No implementation file exists at the verified revision. [accruals.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/accruals.rs): Record-accrual uses an ACR reference built from period and expense account; the atomic receipt route returns through the posting receipt, while the compatibility route writes the journal before its subsidiary record.

Exact planned location: [pinned master](../../../ACCOUNTING-DESIGN.md) line 936; design only, not implementation or execution evidence.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ObligationId, ServiceWindow, EstimateRevision, Money, MatchId`. Coordinate legal transitions by expected schedule revision; reject concurrent transitions without silently overwriting evidence. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Lifecycle projection distinguishes draft estimates, accepted observation and superseded version without replacing historical evidence. Exact direct child contracts: `adjustments.rs`, `cancellation.rs`, `completion.rs`, `reversals.rs`. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Qualified incurred-cost and performance evidence
   ↓
Accounting accruals/lifecycle/mod
   ↓
Accounting journal intent or accrual read view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `accruals/lifecycle/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Missing service evidence; unrelated actual bill; unknown original posting. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ObligationId, ServiceWindow, EstimateRevision, Money, MatchId`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): Version V2 draft is created with V1 already accepted; list V1 accepted and V2 draft distinctly.

Use the [ACC104-01 acceptance case](../../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-01) for the end-to-end boundary. Add module-level checks for this specific rule: Coordinate legal transitions by expected schedule revision; reject concurrent transitions without silently overwriting evidence. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.

## As built, 2027-01-02

Built in `accruals/lifecycle.rs`. Tested by `a_concurrent_transition_is_refused`.
