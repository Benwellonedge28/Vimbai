<!-- Capability Requirements typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the capability requirements contract for Procurement `profiles`. The pinned owner design declares `src/profiles/capability_requirements.rs` at line 688.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Separate need, requisition, scoped authority and approved purchase. A plan, approved budget or product listing does not create order or stock. Customer and Book types use versioned profiles rather than embedding consumer-specific authorization. Attach capability requirements to the exact named profiles boundary, keeping claimed, accepted and independently verified status separate.

# Integration

~~~text
approved business demand and scoped catalogue references
   ↓
Capability Requirements typed evidence
   ↓
qualified sourcing intake
~~~

# Scalability

No semantic limit is imposed on eligible capability requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DemandInvalid`, `ScopeMismatch`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TenantId`, `BookId`, `DemandId`, `RequisitionId`, `ItemRef`, `ExactQuantity`, `Unit`, `NeededAt`, `Edition`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approved need for 12 items with no qualified purchase authority remains an approved demand but no order, stock or payable is created. For this typed boundary: Compare exact 12.340001 and 12.340002 in the same approved `Unit`. Preserve their distinct `ExactQuantity` values and return unsupported precision explicitly if the edition cannot represent them; never turn missing into zero. Use a local synthetic fixture; observe no source writes.
