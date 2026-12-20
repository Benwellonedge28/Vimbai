<!-- Src Cost Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named cost planning module interfaces, including `cost_plan.rs`, `cost_plan_actual_comparison.rs`, `cost_plan_budget_reference.rs`, `cost_plan_revision.rs`, `planned_cost_assignment.rs`, `planned_cost_object.rs`, `planned_cost_rate.rs`, `planned_resource_consumption.rs`. The pinned owner design declares `src/cost_planning/mod.rs` at line 2239.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep measured constraints and hypothetical changes separate. Opportunity costs and capital charges are advisory unless existing policy owners recognize an independent business event. Declare only these mapped child interfaces: `cost_plan.rs`, `cost_plan_actual_comparison.rs`, `cost_plan_budget_reference.rs`, `cost_plan_revision.rs`, `planned_cost_assignment.rs`, `planned_cost_object.rs`, `planned_cost_rate.rs`, `planned_resource_consumption.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `cost_plan.rs`, `cost_plan_actual_comparison.rs`, `cost_plan_budget_reference.rs`, `cost_plan_revision.rs`, `planned_cost_assignment.rs`, `planned_cost_object.rs`, `planned_cost_rate.rs`, `planned_resource_consumption.rs`. Importing the group dispatches no work.

# Integration

~~~text
scenario assumptions and capacity evidence
   ↓
Src Cost Planning module boundary
   ↓
management decision review
~~~

# Scalability

No semantic limit is imposed on legitimate cost planning module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ScenarioMissing`, `Infeasible`, `UnsupportedConstraint`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `ConstraintId`, `CapacityUnit`, `FeasibleStatus`, `EvidenceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A forecast requests 12 units at 1 machine-hour each when qualified capacity is 10 hours. Return the binding 10-hour constraint and unresolved 2-unit gap rather than silently truncating. In a synthetic composition fixture, import each previously qualified child (`cost_plan.rs`, `cost_plan_actual_comparison.rs`, `cost_plan_budget_reference.rs`, `cost_plan_revision.rs`, `planned_cost_assignment.rs`, `planned_cost_object.rs`, `planned_cost_rate.rs`, `planned_resource_consumption.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
