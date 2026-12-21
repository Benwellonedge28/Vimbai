<!-- Requisitions; planned design only, no implementation claimed. -->

# Ownership

This file owns the requisitions module public surface, including amendment.rs, cancellation.rs, consolidation.rs, conversion.rs, creation.rs, requisition.rs, requisition_line.rs, splitting.rs. The pinned owner design declares `src/requisitions/mod.rs` at line 788.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Separate need, requisition, scoped authority and approved purchase. A plan, approved budget or product listing does not create order or stock. Customer and Book types use versioned profiles rather than embedding consumer-specific authorization. Expose the mapped child interfaces: `amendment.rs`, `cancellation.rs`, `consolidation.rs`, `controls/`, `conversion.rs`, `creation.rs`, `requisition.rs`, `requisition_line.rs`, `splitting.rs`, `status.rs`, `submission.rs`, `validation.rs`, `withdrawal.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
approved business demand and scoped catalogue references
   ↓
Requisitions
   ↓
qualified sourcing intake
~~~

# Scalability

No semantic limit is imposed on eligible requisitions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DemandInvalid`, `ScopeMismatch`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TenantId`, `BookId`, `DemandId`, `RequisitionId`, `ItemRef`, `ExactQuantity`, `Unit`, `NeededAt`, `Edition`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approved need for 12 items with no qualified purchase authority remains an approved demand but no order, stock or payable is created. For requisitions, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for amendment.rs, cancellation.rs, consolidation.rs, conversion.rs, creation.rs, requisition.rs, requisition_line.rs, splitting.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
