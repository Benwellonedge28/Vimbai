# Ownership

This file owns the profiles / personal module surface contract for Procurement `profiles/personal`. The planned target `src/profiles/personal/mod.rs` appears in the [pinned master](../../../PROCUREMENT-DESIGN.md) at source line 692.


Exact planned placement: [pinned master](../../../PROCUREMENT-DESIGN.md) at source line 692; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Separate need, requisition, scoped authority and approved purchase. A plan, approved budget or product listing does not create order or stock. Customer and Book types use versioned profiles rather than embedding consumer-specific authorization. Expose the mapped child interfaces: `simplified_purchasing.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Reconciliation rule: Expose the personal purchasing profile and retain individual request identity, with no automatic conversion into a household or organizational requisition.

# Integration

```text
approved business demand and scoped catalogue references
   ↓
profiles / personal module surface
   ↓
qualified sourcing intake
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible profiles / personal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DemandInvalid`, `ScopeMismatch`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TenantId`, `BookId`, `DemandId`, `RequisitionId`, `ItemRef`, `ExactQuantity`, `Unit`, `NeededAt`, `Edition`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): An individual notebook request R1 and household request R2 share a label; read personal profile and verify it returns R1 metadata only, with no new requisition.

Apply [A](../../../PROCUREMENT-ACCEPTANCE-161.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
