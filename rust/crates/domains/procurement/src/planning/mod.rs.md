<!-- Src Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named planning module interfaces, including `annual_plan.rs`, `contingency.rs`, `demand_consolidation.rs`, `estimated_expenditure.rs`, `funding_reference.rs`, `lead_time_inputs.rs`, `milestones.rs`, `plan_line.rs`, `plan_revision.rs`, `procurement_plan.rs`, `procurement_schedule.rs`, `project_plan.rs`, `rolling_plan.rs`, `sourcing_strategy.rs`, `validation.rs`. The pinned owner design declares `src/planning/mod.rs` at line 749.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate need, requisition, scoped authority and approved purchase. A plan, approved budget or product listing does not create order or stock. Customer and Book types use versioned profiles rather than embedding consumer-specific authorization. Expose the mapped child interfaces: `annual_plan.rs`, `contingency.rs`, `demand_consolidation.rs`, `estimated_expenditure.rs`, `funding_reference.rs`, `lead_time_inputs.rs`, `milestones.rs`, `plan_line.rs`, `plan_revision.rs`, `procurement_plan.rs`, `procurement_schedule.rs`, `project_plan.rs`, `rolling_plan.rs`, `sourcing_strategy.rs`, `validation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Expose each previously verified child interface only in its declared role: `annual_plan.rs`, `contingency.rs`, `demand_consolidation.rs`, `estimated_expenditure.rs`, `funding_reference.rs`, `lead_time_inputs.rs`, `milestones.rs`, `plan_line.rs`, `plan_revision.rs`, `procurement_plan.rs`, `procurement_schedule.rs`, `project_plan.rs`, `rolling_plan.rs`, `sourcing_strategy.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved business demand and scoped catalogue references
   ↓
Src Planning module boundary
   ↓
qualified sourcing intake
~~~

# Scalability

No semantic limit is imposed on eligible planning module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DemandInvalid`, `ScopeMismatch`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TenantId`, `BookId`, `DemandId`, `RequisitionId`, `ItemRef`, `ExactQuantity`, `Unit`, `NeededAt`, `Edition`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approved need for 12 items with no qualified purchase authority remains an approved demand but no order, stock or payable is created. In a synthetic composition fixture, import each previously qualified child (`annual_plan.rs`, `contingency.rs`, `demand_consolidation.rs`, `estimated_expenditure.rs`, `funding_reference.rs`, `lead_time_inputs.rs`, `milestones.rs`, `plan_line.rs`, `plan_revision.rs`, `procurement_plan.rs`, `procurement_schedule.rs`, `project_plan.rs`, `rolling_plan.rs`, `sourcing_strategy.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
