<!-- Src Purchasing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `asset_purchase.rs`, `catalogue_purchase.rs`, `consignment_purchase.rs`, `direct_purchase.rs`, `emergency_purchase.rs`, `framework_purchase.rs`, `petty_purchase.rs`, `purchase_case.rs`, `purchase_confirmation.rs`, `purchase_execution.rs`, `purchase_request.rs`, `reconciliation.rs`, `recurring_purchase.rs`, `service_purchase.rs`, `spot_purchase.rs`, `works_purchase.rs`. The pinned owner design declares `src/purchasing/mod.rs` at line 1342.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Approved award is not acceptance or purchase order. Defer commercial record ownership to qualified Purchases/Contracts ports after award, and Budgeting owns reservations. Maintain exact allowed quantities, stable line refs and original approval. A cancellation cannot undo accepted goods by erasing history. Expose the mapped child interfaces: `asset_purchase.rs`, `catalogue_purchase.rs`, `consignment_purchase.rs`, `direct_purchase.rs`, `emergency_purchase.rs`, `framework_purchase.rs`, `petty_purchase.rs`, `purchase_case.rs`, `purchase_confirmation.rs`, `purchase_execution.rs`, `purchase_request.rs`, `reconciliation.rs`, `recurring_purchase.rs`, `service_purchase.rs`, `spot_purchase.rs`, `works_purchase.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `asset_purchase.rs`, `catalogue_purchase.rs`, `consignment_purchase.rs`, `direct_purchase.rs`, `emergency_purchase.rs`, `framework_purchase.rs`, `petty_purchase.rs`, `purchase_case.rs`, `purchase_confirmation.rs`, `purchase_execution.rs`, `purchase_request.rs`, `reconciliation.rs`, `recurring_purchase.rs`, `service_purchase.rs`, `spot_purchase.rs`, `works_purchase.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved award, agreement terms and Budgeting evidence
   ↓
Src Purchasing interface composition
   ↓
qualified order and fulfillment authorization
~~~

# Scalability

No semantic limit is imposed on eligible purchasing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AwardUnaccepted`, `ReservationMissing`, `LimitExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AwardRef`, `AgreementEdition`, `OrderId`, `LineId`, `Unit`, `Amount`, `Currency`, `QuantityAuthorized`, `ReservationReceipt`, `DecisionRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A framework ceiling permits 12 units and two authorized calloffs race for 8 each. At most one 8-unit calloff can reserve capacity at the original revision; an awarded amount alone creates no payable. For this module, compare closure over `asset_purchase.rs`, `catalogue_purchase.rs`, `consignment_purchase.rs`, `direct_purchase.rs`, `emergency_purchase.rs`, `framework_purchase.rs`, `petty_purchase.rs`, `purchase_case.rs`, `purchase_confirmation.rs`, `purchase_execution.rs`, `purchase_request.rs`, `reconciliation.rs`, `recurring_purchase.rs`, `service_purchase.rs`, `spot_purchase.rs`, `works_purchase.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
