<!-- Src Receiving interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `correction.rs`, `damaged_delivery.rs`, `delivery_note_reference.rs`, `duplicate_receipt.rs`, `goods_receipt_reference.rs`, `missing_delivery.rs`, `quantity_reconciliation.rs`, `receipt.rs`, `receipt_line.rs`, `received_quantity.rs`, `receiving_location.rs`, `service_receipt.rs`, `validation.rs`, `works_receipt.rs`. The pinned owner design declares `src/receiving/mod.rs` at line 1420.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate ordered, dispatched, received, inspected, accepted and rejected quantities. Approved inspection or arrival is not acceptance; Inventory owns durable stock movements. Match exact same line, eligible acceptance, scope, currency and quantity. Returns reference original accepted records. Expose the mapped child interfaces: `correction.rs`, `damaged_delivery.rs`, `delivery_note_reference.rs`, `duplicate_receipt.rs`, `goods_receipt_reference.rs`, `missing_delivery.rs`, `quantity_reconciliation.rs`, `receipt.rs`, `receipt_line.rs`, `received_quantity.rs`, `receiving_location.rs`, `service_receipt.rs`, `validation.rs`, `works_receipt.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `correction.rs`, `damaged_delivery.rs`, `delivery_note_reference.rs`, `duplicate_receipt.rs`, `goods_receipt_reference.rs`, `missing_delivery.rs`, `quantity_reconciliation.rs`, `receipt.rs`, `receipt_line.rs`, `received_quantity.rs`, `receiving_location.rs`, `service_receipt.rs`, `validation.rs`, `works_receipt.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped order, actual receipts and verified inspection evidence
   ↓
Src Receiving interface composition
   ↓
acceptance reconciliation and payable candidate
~~~

# Scalability

No semantic limit is imposed on eligible receiving module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QuantityExceeded`, `AcceptanceMissing`, `MatchAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `LineId`, `ShipmentRef`, `ReceivedRef`, `InspectionRef`, `AcceptedQuantity`, `Unit`, `Scope`, `InvoiceRef`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. 12 ordered, 10 dispatched/received, 9 accepted and 1 held. Three remain unaccepted against order; at USD 2.50 each a USD 25 supplier bill has USD 22.50 acceptance evidence and USD 2.50 discrepancy. No payable or payment from dispatch alone. For this module, compare closure over `correction.rs`, `damaged_delivery.rs`, `delivery_note_reference.rs`, `duplicate_receipt.rs`, `goods_receipt_reference.rs`, `missing_delivery.rs`, `quantity_reconciliation.rs`, `receipt.rs`, `receipt_line.rs`, `received_quantity.rs`, `receiving_location.rs`, `service_receipt.rs`, `validation.rs`, `works_receipt.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
