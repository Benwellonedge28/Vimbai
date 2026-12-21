<!-- Src Requirements interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `asset_requirement.rs`, `consolidation.rs`, `delivery_requirement.rs`, `dependencies.rs`, `justification.rs`, `priority.rs`, `quantity_requirement.rs`, `requirement.rs`, `requirement_line.rs`, `service_requirement.rs`, `specification.rs`, `validation.rs`, `works_requirement.rs`. The pinned owner design declares `src/requirements/mod.rs` at line 725.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate need, requisition, scoped authority and approved purchase. A plan, approved budget or product listing does not create order or stock. Customer and Book types use versioned profiles rather than embedding consumer-specific authorization. Expose the mapped child interfaces: `asset_requirement.rs`, `consolidation.rs`, `delivery_requirement.rs`, `dependencies.rs`, `justification.rs`, `priority.rs`, `quantity_requirement.rs`, `requirement.rs`, `requirement_line.rs`, `service_requirement.rs`, `specification.rs`, `validation.rs`, `works_requirement.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `asset_requirement.rs`, `consolidation.rs`, `delivery_requirement.rs`, `dependencies.rs`, `justification.rs`, `priority.rs`, `quantity_requirement.rs`, `requirement.rs`, `requirement_line.rs`, `service_requirement.rs`, `specification.rs`, `validation.rs`, `works_requirement.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved business demand and scoped catalogue references
   ↓
Src Requirements interface composition
   ↓
qualified sourcing intake
~~~

# Scalability

No semantic limit is imposed on eligible requirements module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DemandInvalid`, `ScopeMismatch`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TenantId`, `BookId`, `DemandId`, `RequisitionId`, `ItemRef`, `ExactQuantity`, `Unit`, `NeededAt`, `Edition`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approved need for 12 items with no qualified purchase authority remains an approved demand but no order, stock or payable is created. For this module, compare closure over `asset_requirement.rs`, `consolidation.rs`, `delivery_requirement.rs`, `dependencies.rs`, `justification.rs`, `priority.rs`, `quantity_requirement.rs`, `requirement.rs`, `requirement_line.rs`, `service_requirement.rs`, `specification.rs`, `validation.rs`, `works_requirement.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
