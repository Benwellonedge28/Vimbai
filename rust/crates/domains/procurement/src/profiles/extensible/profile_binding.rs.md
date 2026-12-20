<!-- Procurement profile binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the profile binding contract for Procurement `profiles/extensible`. The planned target `src/profiles/extensible/profile_binding.rs` appears in the pinned master at source line 712.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Separate need, requisition, scoped authority and approved purchase. A plan, approved budget or product listing does not create order or stock. Customer and Book types use versioned profiles rather than embedding consumer-specific authorization. Attach profile binding to the exact named profiles / extensible boundary, keeping claimed, accepted and independently verified status separate

# Integration

~~~text
approved business demand and scoped catalogue references
   ↓
Procurement profile binding contract
   ↓
qualified sourcing intake
~~~

# Scalability

No semantic limit is imposed on eligible profile binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `DemandInvalid`, `ScopeMismatch`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `TenantId`, `BookId`, `DemandId`, `RequisitionId`, `ItemRef`, `ExactQuantity`, `Unit`, `NeededAt`, `Edition`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): An approved need for 12 items with no qualified purchase authority remains an approved demand but no order, stock or payable is created. Exercise the archived profile binding invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
