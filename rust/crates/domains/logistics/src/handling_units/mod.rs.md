<!-- Src Handling Units module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named handling units module interfaces, including `aggregation.rs`, `container_reference.rs`, `contents.rs`, `disaggregation.rs`, `handling_unit.rs`, `hierarchy.rs`, `identification.rs`, `inspection.rs`, `package_reference.rs`, `pallet_reference.rs`, `sealing.rs`, `transfer.rs`, `validation.rs`. The pinned owner design declares `src/handling_units/mod.rs` at line 897.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Differentiate packed, dispatched, physically arrived, custody accepted, inspected and independently accepted inventory. Count only qualified leg/handling-unit transitions. These are record contracts, not loading, routing or vehicle instructions. Expose the mapped child interfaces: `aggregation.rs`, `container_reference.rs`, `contents.rs`, `disaggregation.rs`, `handling_unit.rs`, `hierarchy.rs`, `identification.rs`, `inspection.rs`, `package_reference.rs`, `pallet_reference.rs`, `sealing.rs`, `transfer.rs`, `validation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Expose each previously verified child interface only in its declared role: `aggregation.rs`, `container_reference.rs`, `contents.rs`, `disaggregation.rs`, `handling_unit.rs`, `hierarchy.rs`, `identification.rs`, `inspection.rs`, `package_reference.rs`, `pallet_reference.rs`, `sealing.rs`, `transfer.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped authorized handover and movement observations
   ↓
Src Handling Units module boundary
   ↓
qualification of custody and Logistics completion
~~~

# Scalability

No semantic limit is imposed on eligible handling units module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CustodyGap`, `AcceptanceMissing`, `QuantityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `UnitRef`, `ExactQuantity`, `Unit`, `FromCustodian`, `ToCustodian`, `ObservedAt`, `AcceptanceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten cartons dispatched; warehouse confirms receipt of eight and accepts seven. Report 10 dispatched, 8 custody received, 7 accepted. Unconfirmed cartons and held one remain separate. In a synthetic composition fixture, import each previously qualified child (`aggregation.rs`, `container_reference.rs`, `contents.rs`, `disaggregation.rs`, `handling_unit.rs`, `hierarchy.rs`, `identification.rs`, `inspection.rs`, `package_reference.rs`, `pallet_reference.rs`, `sealing.rs`, `transfer.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
