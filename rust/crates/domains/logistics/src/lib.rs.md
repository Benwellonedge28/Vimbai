# Ownership

This file owns the lib contract for Logistics `src`. The planned target `src/lib.rs` appears in the [pinned master](../LOGISTICS-DESIGN.md) at source line 356.

Exact owning design pin: [rust/crates/domains/logistics/LOGISTICS-DESIGN.md:356](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/logistics/LOGISTICS-DESIGN.md#L356).

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Keep logistics order, physical shipment, carriage-provider acceptance and durable stock effects distinct. Record supported civilian service scope only; a carrier/profile reference does not control fleets, grant route access, select live carriers automatically or execute shipment. Attach lib to the exact named src boundary, keeping claimed, accepted and independently verified status separate.

**File-specific invariant:** Logistics root separates civilian stationery shipping document, provider confirmation, and stock-acceptance document without initiating shipments or routing. Direct owner-local child contracts: `accounting_integration/mod.rs.md`, `approvals/mod.rs.md`, `bookings/mod.rs.md`, `cargo/mod.rs.md`, `carriers/mod.rs.md`, `claims_coordination/mod.rs.md`, `cold_chain/mod.rs.md`, `compliance/mod.rs.md`, `concurrency/mod.rs.md`, `consignments/mod.rs.md`, `consolidation/mod.rs.md`, `containers/mod.rs.md`, `context/mod.rs.md`, `costing_integration/mod.rs.md`, `cross_docking/mod.rs.md`, `custody/mod.rs.md`, `customs_coordination/mod.rs.md`, `damage/mod.rs.md`, `delivery/mod.rs.md`, `demand/mod.rs.md`, `diagnostics/mod.rs.md`, `dispatch/mod.rs.md`, `distributed/mod.rs.md`, `distribution/mod.rs.md`, `environmental_integration/mod.rs.md`, `events/mod.rs.md`, `evidence/mod.rs.md`, `exceptions/mod.rs.md`, `federation/mod.rs.md`, `foundation/mod.rs.md`, `freight_charges/mod.rs.md`, `freight_forwarding/mod.rs.md`, `freight_services/mod.rs.md`, `fulfilment/mod.rs.md`, `handling_units/mod.rs.md`, `inbound/mod.rs.md`, `integration/mod.rs.md`, `intelligence/mod.rs.md`, `internal/mod.rs.md`, `international/mod.rs.md`, `interoperability/mod.rs.md`, `lifecycle/mod.rs.md`, `locations/mod.rs.md`, `logistics_orders/mod.rs.md`, `losses/mod.rs.md`, `migration/mod.rs.md`, `multimodal/mod.rs.md`, `networks/mod.rs.md`, `offline/mod.rs.md`, `optimisation/mod.rs.md`, `outbound/mod.rs.md`, `packaging/mod.rs.md`, `performance/mod.rs.md`, `persistence/mod.rs.md`, `planning/mod.rs.md`, `policies/mod.rs.md`, `privacy/mod.rs.md`, `profiles/mod.rs.md`, `projections/mod.rs.md`, `proof_of_delivery/mod.rs.md`, `queries/mod.rs.md`, `reconciliation/mod.rs.md`, `recovery/mod.rs.md`, `resilience/mod.rs.md`, `reverse_logistics/mod.rs.md`, `risk/mod.rs.md`, `safety/mod.rs.md`, `security/mod.rs.md`, `service_levels/mod.rs.md`, `shipments/mod.rs.md`, `simulation/mod.rs.md`, `specialised_cargo/mod.rs.md`, `synchronisation/mod.rs.md`, `terminals/mod.rs.md`, `tracking/mod.rs.md`, `trade_documents/mod.rs.md`, `verification/mod.rs.md`, `visibility/mod.rs.md`, `warehousing/mod.rs.md`.

# Integration

```text
qualified request, carrier and location references
   ↓
lib
   ↓
shipment coordination and scoped service plan
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CarrierUnqualified`, `LocationUnresolved`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `ConsignmentId`, `CarrierRef`, `LocationId`, `BookScope`, `PlanEdition`, `ServiceWindow`, `EligibilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [K](../LOGISTICS-ACCEPTANCE-161.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** A paper shipment has a provider reference but missing stock acceptance. Reader reports provider reference and unknown acceptance, no carrier activity.

Original acceptance trace: `rust/crates/domains/logistics/LOGISTICS-ACCEPTANCE-161.md#k`. This is design qualification only; execution and owner acceptance remain NotRun.
