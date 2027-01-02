# Ownership

This file owns the proposed Accounting contract for `src/foreign_currency/rates/mod.rs`, listed in the [pinned design](../../../ACCOUNTING-DESIGN.md). Bind rate selection to pair, direction, policy revision and named purpose; missing rates stay missing.

No implementation file exists at the verified revision. [exchange.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/exchange.rs): The legacy exchange-difference view reads up to 4,000 journal records with children before its posted-status and date checks, and classifies settlement by the ExchangeSettlement source label.


Exact planned placement: [pinned master](../../../ACCOUNTING-DESIGN.md) at source line 1206; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ExposureId, Money, RateId, RatePurpose, EffectiveCut, SettlementApplicationId`. Bind rate selection to pair, direction, policy revision and named purpose; missing rates stay missing. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Rate records retain pair, purpose, direction and revision; a quote used for one purpose cannot be relabeled as evidence for another. Explicit child contracts: `effective_date.rs`, `provenance.rs`, `selection.rs`, `supersession.rs`.

# Integration

```text
Document, qualified rates and settlement observations
   ↓
Accounting foreign_currency/rates/mod
   ↓
Accounting FX intent or translated read view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `foreign_currency/rates/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Missing quote; wrong direction or purpose; unverified settlement application. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ExposureId, Money, RateId, RatePurpose, EffectiveCut, SettlementApplicationId`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific acceptance (NotRun): A mock EUR/USD record R1 with purpose Initial and value 1.10 is available but settlement-purpose evidence absent. Rate view returns R1 only for Initial and missing for Settlement.

Use the [ACC104-06 acceptance case](../../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-06) for the end-to-end boundary. Add module-level checks for this specific rule: Bind rate selection to pair, direction, policy revision and named purpose; missing rates stay missing. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.

## As built, 2027-01-02

Built in `foreign_currency/rates.rs`. Tested by `an_initial_rate_is_not_a_settlement_rate`.
