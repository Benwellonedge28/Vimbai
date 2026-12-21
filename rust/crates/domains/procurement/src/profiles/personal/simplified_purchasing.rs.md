<!-- Procurement simplified purchasing contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the simplified purchasing contract for Procurement `profiles/personal`. The planned target `src/profiles/personal/simplified_purchasing.rs` appears in the pinned master at source line 693.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Separate need, requisition, scoped authority and approved purchase. A plan, approved budget or product listing does not create order or stock. Customer and Book types use versioned profiles rather than embedding consumer-specific authorization. Attach simplified purchasing to the exact named profiles / personal boundary, keeping claimed, accepted and independently verified status separate

# Integration

~~~text
approved business demand and scoped catalogue references
   ↓
Procurement simplified purchasing contract
   ↓
qualified sourcing intake
~~~

# Scalability

No semantic limit is imposed on eligible simplified purchasing work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `DemandInvalid`, `ScopeMismatch`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `TenantId`, `BookId`, `DemandId`, `RequisitionId`, `ItemRef`, `ExactQuantity`, `Unit`, `NeededAt`, `Edition`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): An approved need for 12 items with no qualified purchase authority remains an approved demand but no order, stock or payable is created. Check the archived simplified purchasing invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
