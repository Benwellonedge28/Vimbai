<!-- Src Delivery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceptance.rs`, `alternative_delivery.rs`, `arrival_confirmation.rs`, `collection_point_delivery.rs`, `condition_confirmation.rs`, `delivery_assignment.rs`, `delivery_attempt.rs`, `delivery_requirement.rs`, `delivery_window.rs`, `failed_delivery.rs`, `partial_delivery.rs`, `quantity_confirmation.rs`, `recipient_reference.rs`, `reconciliation.rs`, `redelivery.rs`, `refused_delivery.rs`, `unloading_confirmation.rs`. The pinned owner design declares `src/delivery/mod.rs` at line 1577.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Differentiate packed, dispatched, physically arrived, custody accepted, inspected and independently accepted inventory. Count only qualified leg/handling-unit transitions. These are record contracts, not loading, routing or vehicle instructions. Expose the mapped child interfaces: `acceptance.rs`, `alternative_delivery.rs`, `arrival_confirmation.rs`, `collection_point_delivery.rs`, `condition_confirmation.rs`, `delivery_assignment.rs`, `delivery_attempt.rs`, `delivery_requirement.rs`, `delivery_window.rs`, `failed_delivery.rs`, `partial_delivery.rs`, `quantity_confirmation.rs`, `recipient_reference.rs`, `reconciliation.rs`, `redelivery.rs`, `refused_delivery.rs`, `unloading_confirmation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `acceptance.rs`, `alternative_delivery.rs`, `arrival_confirmation.rs`, `collection_point_delivery.rs`, `condition_confirmation.rs`, `delivery_assignment.rs`, `delivery_attempt.rs`, `delivery_requirement.rs`, `delivery_window.rs`, `failed_delivery.rs`, `partial_delivery.rs`, `quantity_confirmation.rs`, `recipient_reference.rs`, `reconciliation.rs`, `redelivery.rs`, `refused_delivery.rs`, `unloading_confirmation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped authorized handover and movement observations
   ↓
Src Delivery interface composition
   ↓
qualification of custody and Logistics completion
~~~

# Scalability

No semantic limit is imposed on eligible delivery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CustodyGap`, `AcceptanceMissing`, `QuantityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `UnitRef`, `ExactQuantity`, `Unit`, `FromCustodian`, `ToCustodian`, `ObservedAt`, `AcceptanceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten cartons dispatched; warehouse confirms receipt of eight and accepts seven. Report 10 dispatched, 8 custody received, 7 accepted. Unconfirmed cartons and held one remain separate. For this module, compare closure over `acceptance.rs`, `alternative_delivery.rs`, `arrival_confirmation.rs`, `collection_point_delivery.rs`, `condition_confirmation.rs`, `delivery_assignment.rs`, `delivery_attempt.rs`, `delivery_requirement.rs`, `delivery_window.rs`, `failed_delivery.rs`, `partial_delivery.rs`, `quantity_confirmation.rs`, `recipient_reference.rs`, `reconciliation.rs`, `redelivery.rs`, `refused_delivery.rs`, `unloading_confirmation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
