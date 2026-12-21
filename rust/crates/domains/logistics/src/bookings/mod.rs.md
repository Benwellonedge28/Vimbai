# Ownership

This file owns the bookings module surface contract for Logistics `bookings`. The planned target `src/bookings/mod.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at pinned source line 1331.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Maintain proposed vs approved booking and itinerary versions; optimization compares permitted in-scope alternatives without dispatch, rerouting, evasion, physical control or arbitrary effects. Unknown capacity stays unqualified. Expose the mapped child interfaces: `allocation.rs`, `amendment.rs`, `booking_confirmation.rs`, `booking_request.rs`, `cancellation.rs`, `capacity_request.rs`, `carrier_offer_reference.rs`, `expiry.rs`, `missed_booking.rs`, `reconciliation.rs`, `transport_booking_reference.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

A booking confirmation describes reserved capacity only and preserves the supplier's independent booking reference.

# Integration

```text
qualified civilian requirements, time windows and constraint evidence
   ↓
bookings module surface
   ↓
inert shipment plan and human review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible bookings module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Carrier accepts booking for 10 crates but no custody event exists. Show confirmed capacity 10, no cargo received or delivered.

Original acceptance context: Apply [L](../../LOGISTICS-ACCEPTANCE-161.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
