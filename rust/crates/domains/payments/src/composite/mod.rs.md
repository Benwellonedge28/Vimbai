# Ownership

This file owns the composite module surface contract for Payments `composite`. The planned target `src/composite/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 931.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

These modules ingest evidence only. Authorization, observed capture, booked cash, clearing, settled funds, application and posting remain distinct. A mixed tender records each amount/source and explicit unknown or residual. No instrument issuance, external capture, debit, refund, transfer or remittance execution. Expose declared child interfaces: `component_amount.rs`, `component_currency.rs`, `component_evidence.rs`, `component_identity.rs`, `component_method.rs`, `component_refund.rs`, `component_reversal.rs`, `component_status.rs`, `composite_payment.rs`, `composite_reconciliation.rs`, `mixed_currency_binding.rs`, `partial_completion.rs`, `payment_component.rs`. Import is inert and cannot approve or move money.

A composite observation preserves each component identity, currency, amount and verification status; unverified or partial components do not inherit status from a verified component.

# Integration

```text
qualified channel and owner observations
   ↓
composite module surface
   ↓
read-only tender and evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible composite module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StageUnverified`, `TenderMismatch`, `SettlementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `TenderKind`, `OwnerRef`, `OriginalSourceRef`, `Amount`, `Currency`, `ValueDate`, `ProviderReceipt`, `Stage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A composite till record contains cash C1 USD20 independently verified and card C2 USD80 acknowledged only; composite shows USD20 verified and USD80 unverified, not USD100 settled.

Apply [N](../../PAYMENTS-ACCEPTANCE-158.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
