# Ownership

This file owns the wallets module surface contract for Payments `wallets`. The planned target `src/wallets/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 834.


Exact planned placement: [pinned master](../../PAYMENTS-DESIGN.md) at source line 834; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

These modules ingest evidence only. Authorization, observed capture, booked cash, clearing, settled funds, application and posting remain distinct. A mixed tender records each amount/source and explicit unknown or residual. No instrument issuance, external capture, debit, refund, transfer or remittance execution. Expose declared child interfaces: `external_wallet_reference.rs`, `wallet_funding_evidence.rs`, `wallet_payment_evidence.rs`, `wallet_provider_binding.rs`, `wallet_receipt_evidence.rs`, `wallet_reconciliation.rs`, `wallet_refund_evidence.rs`, `wallet_transfer_evidence.rs`, `wallet_withdrawal_evidence.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Wallet receipt, refund and withdrawal observations retain independent evidence kinds and original external references; the registry cannot establish actual holdings.

# Integration

```text
qualified channel and owner observations
   ↓
wallets module surface
   ↓
read-only tender and evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible wallets module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StageUnverified`, `TenderMismatch`, `SettlementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `TenderKind`, `OwnerRef`, `OriginalSourceRef`, `Amount`, `Currency`, `ValueDate`, `ProviderReceipt`, `Stage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Synthetic wallet W has receipt R and refund observation F with the same display amount; both remain distinct and no balance or transfer is inferred.

Apply [N](../../PAYMENTS-ACCEPTANCE-158.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
