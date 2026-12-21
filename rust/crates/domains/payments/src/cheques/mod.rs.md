# Ownership

This file owns the cheques module surface contract for Payments `cheques`. The planned target `src/cheques/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 904.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

These modules ingest evidence only. Authorization, observed capture, booked cash, clearing, settled funds, application and posting remain distinct. A mixed tender records each amount/source and explicit unknown or residual. No instrument issuance, external capture, debit, refund, transfer or remittance execution. Expose declared child interfaces: `cancelled_cheque.rs`, `cheque_clearing.rs`, `cheque_deposit.rs`, `cheque_issued.rs`, `cheque_number.rs`, `cheque_received.rs`, `cheque_reconciliation.rs`, `cheque_reference.rs`, `dishonoured_cheque.rs`, `drawee_reference.rs`, `drawer_reference.rs`, `postdated_cheque.rs`, `replacement_cheque.rs`, `stale_cheque.rs`. Import is inert and cannot approve or move money.

Recorded receipt of a cheque and its independent clearing or dishonour evidence are distinct lifecycle observations; issuing or receiving alone cannot indicate cash availability.

# Integration

```text
qualified channel and owner observations
   ↓
cheques module surface
   ↓
read-only tender and evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible cheques module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StageUnverified`, `TenderMismatch`, `SettlementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `TenderKind`, `OwnerRef`, `OriginalSourceRef`, `Amount`, `Currency`, `ValueDate`, `ProviderReceipt`, `Stage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Record synthetic cheque Q1 USD20 as received then independent dishonour evidence D1. The history retains received and dishonoured observations and no cleared cash amount.

Apply [N](../../PAYMENTS-ACCEPTANCE-158.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
