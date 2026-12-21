<!-- Logistics supplier dispatch reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the supplier dispatch reference contract for Logistics `inbound`. The planned target `src/inbound/supplier_dispatch_reference.rs` appears in the pinned master at source line 1146.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Differentiate packed, dispatched, physically arrived, custody accepted, inspected and independently accepted inventory. Count only qualified leg/handling-unit transitions. These are record contracts, not loading, routing or vehicle instructions. For supplier dispatch reference use original scoped line/consignment and exact quantity. Arrival, custody, accepted stock and posted costs require separate owner evidence

# Integration

~~~text
scoped authorized handover and movement observations
   ↓
Logistics supplier dispatch reference contract
   ↓
qualification of custody and Logistics completion
~~~

# Scalability

No semantic limit is imposed on eligible supplier dispatch reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CustodyGap`, `AcceptanceMissing`, `QuantityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `ConsignmentId`, `LegId`, `UnitRef`, `ExactQuantity`, `Unit`, `FromCustodian`, `ToCustodian`, `ObservedAt`, `AcceptanceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Ten cartons dispatched; warehouse confirms receipt of eight and accepts seven. Report 10 dispatched, 8 custody received, 7 accepted. Unconfirmed cartons and held one remain separate. Check the supplier dispatch reference boundary against the named owner proof.
