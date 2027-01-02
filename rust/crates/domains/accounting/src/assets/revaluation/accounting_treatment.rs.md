<!-- Accounting accounting treatment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed Accounting contract for `src/assets/revaluation/accounting_treatment.rs`, listed in the pinned design. Route increases and decreases against prior balances for the same asset class and reserve scope according to approved policy. No implementation file exists at the verified revision. depreciation.rs: Post-month uses one entry per asset register row. The receipt-capable path recovers a prior posting and checks row linkage, while the compatibility path writes the journal then records the link.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability; no external dispatch, physical control, or financial effect.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `AssetId, ComponentId, MeasurementRevision, Money, EffectiveDate`. Route increases and decreases against prior balances for the same asset class and reserve scope according to approved policy. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

# Integration

~~~text
Assets register and approved valuation evidence
   ↓
Accounting accounting treatment contract
   ↓
Accounting asset charge, carrying-value view or journal intent
~~~

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `assets/revaluation/accounting_treatment`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Invalid asset revision; missing measurement or usage; disposal evidence unqualified. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `AssetId, ComponentId, MeasurementRevision, Money, EffectiveDate`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

**Proposed; NotRun.** **Assets / NotRun.** Cost USD 120, residual USD 20 and 10 eligible equal periods yield USD 10 each. At USD 20 carrying amount a further charge is zero; remain in the register unless separately approved for derecognition. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped accounting treatment evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `assets/revaluation/accounting_treatment.rs`. Tested by `increases_and_decreases_meet_earlier_balances_first`.
