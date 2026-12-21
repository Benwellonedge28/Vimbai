# Ownership

This file owns the profiles / specialised module surface contract for Logistics `profiles/specialised`. The planned target `src/profiles/specialised/mod.rs` appears in the [pinned master](../../../LOGISTICS-DESIGN.md) at source line 553.

Exact owning design pin: [rust/crates/domains/logistics/LOGISTICS-DESIGN.md:553](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/logistics/LOGISTICS-DESIGN.md#L553).

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Keep logistics order, physical shipment, carriage-provider acceptance and durable stock effects distinct. Record supported civilian service scope only; a carrier/profile reference does not control fleets, grant route access, select live carriers automatically or execute shipment. Expose the mapped child interfaces: `humanitarian.rs`, `medical.rs`, `perishable.rs`, `regulated.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

**File-specific invariant:** Compose externally authored ordinary consignment administrative profile-document metadata and independent review statuses, without deriving cargo handling, routes, clearance or control. Direct owner-local child contracts: `humanitarian.rs.md`, `medical.rs.md`, `perishable.rs.md`, `regulated.rs.md`.

# Integration

```text
qualified request, carrier and location references
   ↓
profiles / specialised module surface
   ↓
shipment coordination and scoped service plan
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible profiles / specialised module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CarrierUnqualified`, `LocationUnresolved`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `ConsignmentId`, `CarrierRef`, `LocationId`, `BookScope`, `PlanEdition`, `ServiceWindow`, `EligibilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [K](../../../LOGISTICS-ACCEPTANCE-161.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Reader receives profile document P1 reviewed and P2 pending; no service selection or shipment approval inferred.

Original acceptance trace: `rust/crates/domains/logistics/LOGISTICS-ACCEPTANCE-161.md#k`. This is design qualification only; execution and owner acceptance remain NotRun.
