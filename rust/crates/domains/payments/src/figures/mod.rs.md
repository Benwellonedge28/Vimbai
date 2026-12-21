# Ownership

This file owns the figures module surface contract for Payments `figures`. The planned target `src/figures/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 1685.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Preserve source bytes by reference, stable source identity, provenance, exact amounts and currency basis. Parse partial and invalid inputs explicitly. External FX observations do not authorize conversion or prove settlement. Expose declared child interfaces: `allocated_amount.rs`, `available_amount.rs`, `disputed_amount.rs`, `fee_total.rs`, `gross_amount.rs`, `monetary_reconciliation.rs`, `net_amount.rs`, `payment_total.rs`, `refundable_amount.rs`, `refunded_amount.rs`, `residual_amount.rs`, `reversed_amount.rs`, `settlement_total.rs`, `tax_amount_binding.rs`. Import is inert and cannot approve or move money.

Figures distinguish gross, fee, settlement and allocation evidence classes, and do not subtract unverified fee or allocation to invent spendable totals.

# Integration

```text
qualified original receipts, sources and approved intake
   ↓
figures module surface
   ↓
immutable reviewed payment observations
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible figures module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IntakeIncomplete`, `UnknownCurrency`, `SourceConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecordId`, `SourceRowId`, `ScopedProviderRef`, `ExactAmount`, `Currency`, `RateRef`, `ObservedAt`, `SourceEvidence`, `ReviewStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic gross observation USD100 with fee evidence USD3 and missing settlement receipt displays USD100 observed gross, USD3 evidenced fee and USD97 projected only; no allocation effect.

Apply [M](../../PAYMENTS-ACCEPTANCE-158.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
