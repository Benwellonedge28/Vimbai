<!-- Warehousing; planned design only, no implementation claimed. -->

# Ownership

This file owns the warehousing module public surface, including congestion.rs, operating_requirements.rs, reconciliation.rs, service_status.rs, throughput.rs, warehouse_reference.rs. The pinned owner design declares `src/warehousing/mod.rs` at line 1204.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Differentiate packed, dispatched, physically arrived, custody accepted, inspected and independently accepted inventory. Count only qualified leg/handling-unit transitions. These are record contracts, not loading, routing or vehicle instructions. Expose the mapped child interfaces: `appointments/`, `congestion.rs`, `handling/`, `operating_requirements.rs`, `preparation/`, `reconciliation.rs`, `service_status.rs`, `throughput.rs`, `warehouse_reference.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
scoped authorized handover and movement observations
   ↓
Warehousing
   ↓
qualification of custody and Logistics completion
~~~

# Scalability

No semantic limit is imposed on eligible warehousing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CustodyGap`, `AcceptanceMissing`, `QuantityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `UnitRef`, `ExactQuantity`, `Unit`, `FromCustodian`, `ToCustodian`, `ObservedAt`, `AcceptanceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten cartons dispatched; warehouse confirms receipt of eight and accepts seven. Report 10 dispatched, 8 custody received, 7 accepted. Unconfirmed cartons and held one remain separate. For warehousing, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for congestion.rs, operating_requirements.rs, reconciliation.rs, service_status.rs, throughput.rs, warehouse_reference.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
