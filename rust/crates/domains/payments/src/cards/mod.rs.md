# Ownership

This file owns the cards module surface contract for Payments `cards`. The planned target `src/cards/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 856.

Exact repository placement verified against [pinned master](../../PAYMENTS-DESIGN.md) line 856 for `rust/crates/domains/payments/src/cards/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

These modules ingest evidence only. Authorization, observed capture, booked cash, clearing, settled funds, application and posting remain distinct. A mixed tender records each amount/source and explicit unknown or residual. No instrument issuance, external capture, debit, refund, transfer or remittance execution. Expose declared child interfaces: `authorisations/`, `captures/`, `card_network_binding.rs`, `card_payment_reference.rs`, `clearing/`, `masked_instrument_reference.rs`, `merchant_reference.rs`, `settlement/`, `terminal_reference.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Card record catalogue preserves opaque instrument reference and recorded event metadata by source revision; it does not process any payment or disclose card data. Exact local direct children: card_payment_reference.rs, masked_instrument_reference.rs, card_network_binding.rs, merchant_reference.rs, terminal_reference.rs, authorisations/mod.rs, captures/mod.rs, clearing/mod.rs, settlement/mod.rs.

Exact direct planned child contracts: `authorisations/mod.rs.md`, `captures/mod.rs.md`, `card_network_binding.rs.md`, `card_payment_reference.rs.md`, `clearing/mod.rs.md`, `masked_instrument_reference.rs.md`, `merchant_reference.rs.md`, `settlement/mod.rs.md`, `terminal_reference.rs.md`.

# Integration

```text
qualified channel and owner observations
   ↓
cards module surface
   ↓
read-only tender and evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible cards module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StageUnverified`, `TenderMismatch`, `SettlementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `TenderKind`, `OwnerRef`, `OriginalSourceRef`, `Amount`, `Currency`, `ValueDate`, `ProviderReceipt`, `Stage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two mock instrument descriptors have same display label but distinct opaque IDs and historical status; reader preserves them and never accesses instrument data.

Case trace: [n](../../PAYMENTS-ACCEPTANCE-158.md#n).

Apply [N](../../PAYMENTS-ACCEPTANCE-158.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
