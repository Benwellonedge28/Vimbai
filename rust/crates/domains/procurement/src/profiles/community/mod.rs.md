# Ownership

This file owns the profiles / community module surface contract for Procurement `profiles/community`. The planned target `src/profiles/community/mod.rs` appears in the [pinned master](../../../PROCUREMENT-DESIGN.md) at source line 698.


Exact planned placement: [pinned master](../../../PROCUREMENT-DESIGN.md) at source line 698; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Separate need, requisition, scoped authority and approved purchase. A plan, approved budget or product listing does not create order or stock. Customer and Book types use versioned profiles rather than embedding consumer-specific authorization. Expose the mapped child interfaces: `collective_purchasing.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Reconciliation rule: Expose community procurement profile metadata while retaining the original initiative reference on each requisition draft independently from any award record.

# Integration

```text
approved business demand and scoped catalogue references
   ↓
profiles / community module surface
   ↓
qualified sourcing intake
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible profiles / community module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DemandInvalid`, `ScopeMismatch`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TenantId`, `BookId`, `DemandId`, `RequisitionId`, `ItemRef`, `ExactQuantity`, `Unit`, `NeededAt`, `Edition`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Create community meeting stationery requests for initiatives I1 and I2; the facade returns two separate original draft references and zero awards.

Apply [A](../../../PROCUREMENT-ACCEPTANCE-161.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
