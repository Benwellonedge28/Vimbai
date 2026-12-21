# Ownership

This file owns the profiles / household module surface contract for Procurement `profiles/household`. The planned target `src/profiles/household/mod.rs` appears in the [pinned master](../../../PROCUREMENT-DESIGN.md) at source line 695.


Exact planned placement: [pinned master](../../../PROCUREMENT-DESIGN.md) at source line 695; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Separate need, requisition, scoped authority and approved purchase. A plan, approved budget or product listing does not create order or stock. Customer and Book types use versioned profiles rather than embedding consumer-specific authorization. Expose the mapped child interfaces: `shared_purchasing.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Reconciliation rule: The shared purchasing interface provides household-specific request metadata without changing whose record a personal request belongs to or implying an order.

# Integration

```text
approved business demand and scoped catalogue references
   ↓
profiles / household module surface
   ↓
qualified sourcing intake
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible profiles / household module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DemandInvalid`, `ScopeMismatch`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TenantId`, `BookId`, `DemandId`, `RequisitionId`, `ItemRef`, `ExactQuantity`, `Unit`, `NeededAt`, `Edition`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Two household members have stationery requests bearing different origin record IDs; the profile returns both IDs with original origin metadata and creates no combined order.

Apply [A](../../../PROCUREMENT-ACCEPTANCE-161.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
