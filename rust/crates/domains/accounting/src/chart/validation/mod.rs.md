# Ownership

This file owns the proposed Accounting contract for `src/chart/validation/mod.rs`, listed in the [pinned design](../../../ACCOUNTING-DESIGN.md). Return typed results for eligibility, uniqueness and usage without editing chart state.

No implementation file exists at the verified revision.

Exact planned location: [pinned master](../../../ACCOUNTING-DESIGN.md) line 579; design only, not implementation or execution evidence.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Return typed results for eligibility, uniqueness and usage without editing chart state. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Validation observation names exact chart revision and checked account set; incomplete scope cannot become passed evidence. Exact direct child contracts: `historical_usage.rs`, `posting_eligibility.rs`, `uniqueness.rs`. Future child design only; existing flat source remains sole active root until separately reviewed atomic compatibility migration.

# Integration

```text
Authorized Book chart edits and mapped account usage
   ↓
Accounting chart/validation/mod
   ↓
Accounting account resolver or chart read view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `chart/validation/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Cycle; historical-use unknown; conflicting code or revision. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): Revision R2 check covers A1 but not A2; return partial and exact missing A2.

Use the [ACC104-07 acceptance case](../../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-07) for the end-to-end boundary. Add module-level checks for this specific rule: Return typed results for eligibility, uniqueness and usage without editing chart state. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.

## As built, 2027-01-02

Built in `chart/validation.rs`.
