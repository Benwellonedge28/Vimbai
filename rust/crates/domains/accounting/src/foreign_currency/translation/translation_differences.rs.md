<!-- Accounting translation differences contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed Accounting contract for `src/foreign_currency/translation/translation_differences.rs`, listed in the pinned design. Compute translation adjustment from the coherent group cut and route under policy; never treat translation as cash. No implementation file exists at the verified revision. exchange.rs: The legacy exchange-difference view reads up to 4,000 journal records with children before its posted-status and date checks, and classifies settlement by the ExchangeSettlement source label.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability; no external dispatch, physical control, or financial effect.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ExposureId, Money, RateId, RatePurpose, EffectiveCut, SettlementApplicationId`. Compute translation adjustment from the coherent group cut and route under policy; never treat translation as cash. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

# Integration

~~~text
Document, qualified rates and settlement observations
   ↓
Accounting translation differences contract
   ↓
Accounting FX intent or translated read view
~~~

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `foreign_currency/translation/translation_differences`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Missing quote; wrong direction or purpose; unverified settlement application. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ExposureId, Money, RateId, RatePurpose, EffectiveCut, SettlementApplicationId`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

**Proposed; NotRun.** **Foreign Currency / NotRun.** EUR 100 initially at USD 1.10/EUR carries USD 110. Apply accepted EUR 40 at USD 1.20/EUR with no intervening remeasurement: USD 48 consideration, USD 44 carrying portion, USD 4 gain on an asset, EUR 60 and USD 66 remain. Replay does not consume residual twice. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped translation differences evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `foreign_currency/translation/translation_differences.rs`. Tested by `the_difference_is_not_cash`.
