# Ownership

This file owns the proposed Accounting contract for `src/foreign_currency/revaluation/mod.rs`, listed in the [pinned design](../../../ACCOUNTING-DESIGN.md). Bind cutoff, source balance and rate revisions to revaluation identity; recover committed outcome before reattempt.

No implementation file exists at the verified revision. [exchange.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/exchange.rs): The legacy exchange-difference view reads up to 4,000 journal records with children before its posted-status and date checks, and classifies settlement by the ExchangeSettlement source label.


Exact planned placement: [pinned master](../../../ACCOUNTING-DESIGN.md) at source line 1218; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ExposureId, Money, RateId, RatePurpose, EffectiveCut, SettlementApplicationId`. Bind cutoff, source balance and rate revisions to revaluation identity; recover committed outcome before reattempt. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Revaluation evidence keys include source balance revision and effective cut; later evidence cannot silently replace earlier acknowledged results. Explicit child contracts: `accounting_treatment.rs`, `calculation.rs`, `unrealised.rs`.

# Integration

```text
Document, qualified rates and settlement observations
   ↓
Accounting foreign_currency/revaluation/mod
   ↓
Accounting FX intent or translated read view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `foreign_currency/revaluation/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Missing quote; wrong direction or purpose; unverified settlement application. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ExposureId, Money, RateId, RatePurpose, EffectiveCut, SettlementApplicationId`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific acceptance (NotRun): Two synthetic revaluation rows for the same exposure E1, cutoff C1 vs C2, each independently evidenced; view retains both revisions and does not collapse by matching amount.

Use the [ACC104-06 acceptance case](../../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-06) for the end-to-end boundary. Add module-level checks for this specific rule: Bind cutoff, source balance and rate revisions to revaluation identity; recover committed outcome before reattempt. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.

## As built, 2027-01-02

Built in `foreign_currency/revaluation.rs`. Tested by `a_committed_revaluation_is_recovered_not_redone`.
