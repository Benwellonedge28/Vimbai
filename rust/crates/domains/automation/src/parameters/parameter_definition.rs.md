<!-- Automation parameter definition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the parameter definition contract for Automation `parameters`. The planned target `src/parameters/parameter_definition.rs` appears in the pinned master at source line 1017.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Evaluate pure allowlisted predicates without arbitrary code. Stable priority and identity order; unresolved conflicting rules stop. A true predicate produces eligibility only, not action authority or completed effect; Workflow owns full approval and process graphs. Preserve original parameter definition and approved versioned capabilities. Unsupported source content remains inert and incompatible migration cannot overwrite history.

# Integration

~~~text
approved closed rule definitions and scoped typed evidence
   ↓
Automation parameter definition contract
   ↓
deterministic eligibility and workflow handoff
~~~

# Scalability

No semantic limit is imposed on eligible parameter definition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RuleConflict`, `PredicateUnknown`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RuleId`, `Version`, `InputSnapshot`, `BranchId`, `Priority`, `WorkflowRef`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two eligible rules conflict at same rank and no approved tie rule. Return explicit conflict and do not enqueue effect. Replay with permuted observations preserves candidate set. Verify the parameter definition result tracks its own scoped evidence; an unavailable owner result stays unresolved.
