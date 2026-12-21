# Ownership

This file owns the lib contract for Procurement `src`. The planned target `src/lib.rs` appears in the [pinned master](../PROCUREMENT-DESIGN.md) at source line 505.

Exact owning design pin: [rust/crates/domains/procurement/PROCUREMENT-DESIGN.md:505](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/procurement/PROCUREMENT-DESIGN.md#L505).

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Separate need, requisition, scoped authority and approved purchase. A plan, approved budget or product listing does not create order or stock. Customer and Book types use versioned profiles rather than embedding consumer-specific authorization. Attach lib to the exact named src boundary, keeping claimed, accepted and independently verified status separate.

**File-specific invariant:** Procurement root displays requested stationery quantities, received quote references and independent purchase commitment records without issuing awards. Direct owner-local child contracts: `acceptance/mod.rs.md`, `agreements/mod.rs.md`, `approvals/mod.rs.md`, `awards/mod.rs.md`, `cancellations/mod.rs.md`, `claims/mod.rs.md`, `collaborative/mod.rs.md`, `commercial_terms/mod.rs.md`, `commitments/mod.rs.md`, `concurrency/mod.rs.md`, `context/mod.rs.md`, `controls/mod.rs.md`, `diagnostics/mod.rs.md`, `disputes/mod.rs.md`, `evaluation/mod.rs.md`, `events/mod.rs.md`, `evidence/mod.rs.md`, `foundation/mod.rs.md`, `fulfilment/mod.rs.md`, `inspection/mod.rs.md`, `integration/mod.rs.md`, `international/mod.rs.md`, `interoperability/mod.rs.md`, `lifecycle/mod.rs.md`, `matching/mod.rs.md`, `migration/mod.rs.md`, `negotiations/mod.rs.md`, `offline/mod.rs.md`, `performance/mod.rs.md`, `persistence/mod.rs.md`, `planning/mod.rs.md`, `policies/mod.rs.md`, `privacy/mod.rs.md`, `profiles/mod.rs.md`, `projections/mod.rs.md`, `public_procurement/mod.rs.md`, `purchase_orders/mod.rs.md`, `purchasing/mod.rs.md`, `qualification/mod.rs.md`, `queries/mod.rs.md`, `quotations/mod.rs.md`, `receiving/mod.rs.md`, `reconciliation/mod.rs.md`, `recovery/mod.rs.md`, `requirements/mod.rs.md`, `requisitions/mod.rs.md`, `resilience/mod.rs.md`, `returns/mod.rs.md`, `security/mod.rs.md`, `sourcing/mod.rs.md`, `supplier_performance/mod.rs.md`, `suppliers/mod.rs.md`, `supply_risk/mod.rs.md`, `sustainable/mod.rs.md`, `synchronisation/mod.rs.md`, `tenders/mod.rs.md`, `verification/mod.rs.md`.

# Integration

```text
approved business demand and scoped catalogue references
   ↓
lib
   ↓
qualified sourcing intake
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DemandInvalid`, `ScopeMismatch`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TenantId`, `BookId`, `DemandId`, `RequisitionId`, `ItemRef`, `ExactQuantity`, `Unit`, `NeededAt`, `Edition`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A](../PROCUREMENT-ACCEPTANCE-161.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two office-paper quotes exist but no commitment evidence. Reader preserves both and reports award unknown, not chosen or paid.

Original acceptance trace: `rust/crates/domains/procurement/PROCUREMENT-ACCEPTANCE-161.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
