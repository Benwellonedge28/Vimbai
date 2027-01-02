# Ownership

This file owns the proposed Accounting contract for `src/assets/impairment/mod.rs`, listed in the [pinned design](../../../ACCOUNTING-DESIGN.md). Route assessment, measured loss and permitted reversal as distinct approved transitions.

No implementation file exists at the verified revision. [depreciation.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/depreciation.rs): Post-month uses one entry per asset register row. The receipt-capable path recovers a prior posting and checks row linkage, while the compatibility path writes the journal then records the link.


Exact planned placement: [pinned master](../../../ACCOUNTING-DESIGN.md) at source line 1097; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `AssetId, ComponentId, MeasurementRevision, Money, EffectiveDate`. Route assessment, measured loss and permitted reversal as distinct approved transitions. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: Assessment evidence, recognized revision and separately evidenced reversal remain distinguishable in historical views. Explicit child contracts: `indicators.rs`, `recognition.rs`, `recoverable_amount.rs`, `reversal.rs`.

# Integration

```text
Assets register and approved valuation evidence
   ↓
Accounting assets/impairment/mod
   ↓
Accounting asset charge, carrying-value view or journal intent
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `assets/impairment/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Invalid asset revision; missing measurement or usage; disposal evidence unqualified. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `AssetId, ComponentId, MeasurementRevision, Money, EffectiveDate`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific acceptance (NotRun): An inert asset fixture includes assessment I1 USD10 without accepted recognition evidence. View retains I1 as assessed and original carrying value USD20 without labeling loss posted.

Use the [ACC104-02 acceptance case](../../../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-02) for the end-to-end boundary. Add module-level checks for this specific rule: Route assessment, measured loss and permitted reversal as distinct approved transitions. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.

## As built, 2027-01-02

Built in `assets/impairment.rs`. Tested by `an_assessment_is_not_a_loss`.
