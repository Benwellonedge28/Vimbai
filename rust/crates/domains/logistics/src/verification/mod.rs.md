<!-- Src Verification interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `consignment_verification.rs`, `custody_verification.rs`, `delivery_verification.rs`, `financial_reference_verification.rs`, `handling_unit_verification.rs`, `independent_verification.rs`, `invariant_verification.rs`, `inventory_reference_verification.rs`, `network_verification.rs`, `quantity_verification.rs`, `recovery_verification.rs`, `shipment_verification.rs`. The pinned owner design declares `src/verification/mod.rs` at line 2988.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Costing owns calculation basis, original accepted freight and tariff are evidenced separately, Accounting owns recognition and Ledger Services durable posting. Environmental estimates are labelled separately from observation; no payment or invoice from arrival alone. Expose the mapped child interfaces: `consignment_verification.rs`, `custody_verification.rs`, `delivery_verification.rs`, `financial_reference_verification.rs`, `handling_unit_verification.rs`, `independent_verification.rs`, `invariant_verification.rs`, `inventory_reference_verification.rs`, `network_verification.rs`, `quantity_verification.rs`, `recovery_verification.rs`, `shipment_verification.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `consignment_verification.rs`, `custody_verification.rs`, `delivery_verification.rs`, `financial_reference_verification.rs`, `handling_unit_verification.rs`, `independent_verification.rs`, `invariant_verification.rs`, `inventory_reference_verification.rs`, `network_verification.rs`, `quantity_verification.rs`, `recovery_verification.rs`, `shipment_verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified transport, care, contract and financial records
   ↓
Src Verification interface composition
   ↓
owner-specific shipment and financial handoffs
~~~

# Scalability

No semantic limit is imposed on eligible verification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ChargeUnqualified`, `OwnerReceiptMissing`, `ReconciliationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ChargeCandidateId`, `LegId`, `AcceptedQuantity`, `RateEdition`, `Currency`, `ApprovalRef`, `SourceRecordRef`, `LedgerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 2-per-unit qualified rate and seven accepted units support USD 14 charge candidate. Dispatched 10 does not support USD 20. No issued document, settled payment or posted status without independent receipts. For this module, compare closure over `consignment_verification.rs`, `custody_verification.rs`, `delivery_verification.rs`, `financial_reference_verification.rs`, `handling_unit_verification.rs`, `independent_verification.rs`, `invariant_verification.rs`, `inventory_reference_verification.rs`, `network_verification.rs`, `quantity_verification.rs`, `recovery_verification.rs`, `shipment_verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
