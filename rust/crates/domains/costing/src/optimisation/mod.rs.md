<!-- Src Optimisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capacity_constraint.rs`, `cost_constraint.rs`, `cost_optimisation_problem.rs`, `infeasibility_explanation.rs`, `objective_definition.rs`, `optimisation_evidence.rs`, `optimisation_result.rs`, `optimisation_solver_reference.rs`, `quality_constraint.rs`, `regulatory_constraint_reference.rs`, `resource_constraint.rs`. The pinned owner design declares `src/optimisation/mod.rs` at line 2145.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep measured constraints and hypothetical changes separate. Opportunity costs and capital charges are advisory unless existing policy owners recognize an independent business event. Declare only these mapped child interfaces: `capacity_constraint.rs`, `cost_constraint.rs`, `cost_optimisation_problem.rs`, `infeasibility_explanation.rs`, `objective_definition.rs`, `optimisation_evidence.rs`, `optimisation_result.rs`, `optimisation_solver_reference.rs`, `quality_constraint.rs`, `regulatory_constraint_reference.rs`, `resource_constraint.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `capacity_constraint.rs`, `cost_constraint.rs`, `cost_optimisation_problem.rs`, `infeasibility_explanation.rs`, `objective_definition.rs`, `optimisation_evidence.rs`, `optimisation_result.rs`, `optimisation_solver_reference.rs`, `quality_constraint.rs`, `regulatory_constraint_reference.rs`, `resource_constraint.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scenario assumptions and capacity evidence
   ↓
Src Optimisation interface composition
   ↓
management decision review
~~~

# Scalability

No semantic limit is imposed on legitimate optimisation module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ScenarioMissing`, `Infeasible`, `UnsupportedConstraint`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `ConstraintId`, `CapacityUnit`, `FeasibleStatus`, `EvidenceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A forecast requests 12 units at 1 machine-hour each when qualified capacity is 10 hours. Return the binding 10-hour constraint and unresolved 2-unit gap rather than silently truncating. For this module, compare closure over `capacity_constraint.rs`, `cost_constraint.rs`, `cost_optimisation_problem.rs`, `infeasibility_explanation.rs`, `objective_definition.rs`, `optimisation_evidence.rs`, `optimisation_result.rs`, `optimisation_solver_reference.rs`, `quality_constraint.rs`, `regulatory_constraint_reference.rs`, `resource_constraint.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
