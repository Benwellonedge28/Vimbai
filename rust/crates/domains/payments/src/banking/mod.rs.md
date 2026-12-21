# Ownership

This file owns the banking module surface contract for Payments `banking`. The planned target `src/banking/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 775.


Exact planned placement: [pinned master](../../PAYMENTS-DESIGN.md) at source line 775; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

These modules ingest evidence only. Authorization, observed capture, booked cash, clearing, settled funds, application and posting remain distinct. A mixed tender records each amount/source and explicit unknown or residual. No instrument issuance, external capture, debit, refund, transfer or remittance execution. Expose declared child interfaces: `bank_account_binding.rs`, `bank_payment_evidence.rs`, `bank_reference.rs`, `collections/`, `statements/`, `transfer_reference.rs`, `transfers/`. Import is inert and cannot approve or move money.

Reconciliation rule: Maintain statement, external reference, collection observation and transfer reference as independent evidence categories in the read-side banking view.

# Integration

```text
qualified channel and owner observations
   ↓
banking module surface
   ↓
read-only tender and evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible banking module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StageUnverified`, `TenderMismatch`, `SettlementUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `TenderKind`, `OwnerRef`, `OriginalSourceRef`, `Amount`, `Currency`, `ValueDate`, `ProviderReceipt`, `Stage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Given a collection reference and a statement reference for distinct entries with equal amount, preserve both and leave any correspondence unresolved.

Apply [N](../../PAYMENTS-ACCEPTANCE-158.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
