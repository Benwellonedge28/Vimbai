# Ownership

This file owns the proposed Accounting contract for `src/periods/year_end/mod.rs`, listed in the [pinned design](../../../ACCOUNTING-DESIGN.md). Coordinate fiscal cut, retained earnings, carry-forward and opening proof; use supplied fiscal calendar, not a mandatory December close.

No implementation file exists at the verified revision. [year_end_close.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/year_end_close.rs): Close-year reads posted activity, emits a YEC reference keyed by year, posts closing lines and then remembers a separate year-end record.

Exact planned location: [pinned master](../../../ACCOUNTING-DESIGN.md) line 896; design only, not implementation or execution evidence.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `PeriodId, LedgerCut, CloseIntentId, ApprovalRevision, OpeningCut`. Coordinate fiscal cut, retained earnings, carry-forward and opening proof; use supplied fiscal calendar, not a mandatory December close. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Year-end reporting observation keeps original fiscal cut and independent qualification state, without treating a generated projection as closed period. Exact direct child contracts: `carry_forward.rs`, `closing_intents.rs`, `completion.rs`, `opening_validation.rs`, `retained_earnings.rs`. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Approved fiscal calendar and coherent posted-activity cut
   ↓
Accounting periods/year_end/mod
   ↓
Close coordinator, Ledger Services or opening balance validation
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `periods/year_end/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Unresolved submit; stale approval; missing opening evidence. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `PeriodId, LedgerCut, CloseIntentId, ApprovalRevision, OpeningCut`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): Generated report G1 covers year Y1 but no close receipt; year-end closure stays unknown.

Use the [ACC104-09 acceptance case](../../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-09) for the end-to-end boundary. Add module-level checks for this specific rule: Coordinate fiscal cut, retained earnings, carry-forward and opening proof; use supplied fiscal calendar, not a mandatory December close. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.

## As built, 2027-01-02

Built in `periods/year_end.rs`.
