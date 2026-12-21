# Ownership

This file owns the workflow / steps module surface contract for Automation `workflow/steps`. The planned target `src/workflow/steps/mod.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 709.

Exact repository placement verified against [pinned master](../../../AUTOMATION-DESIGN.md) line 709 for `rust/crates/domains/automation/src/workflow/steps/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Evaluate pure allowlisted predicates without arbitrary code. Stable priority and identity order; unresolved conflicting rules stop. A true predicate produces eligibility only, not action authority or completed effect; Workflow owns full approval and process graphs. Expose mapped local interfaces: `action_step.rs`, `approval_step.rs`, `completion_step.rs`, `condition_step.rs`, `iteration_step.rs`, `notification_step.rs`, `parallel_step.rs`, `subworkflow_step.rs`, `wait_step.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: The future inert facade exposes exactly these declared child interface descriptors: action_step.rs, approval_step.rs, completion_step.rs, condition_step.rs, iteration_step.rs, notification_step.rs, parallel_step.rs, subworkflow_step.rs, wait_step.rs. The facade enumerates declarative step kinds, independent of concrete execution outcomes. No import or enumeration performs an operation, grants rights or migrates active source.

Exact direct planned child contracts: `action_step.rs.md`, `approval_step.rs.md`, `completion_step.rs.md`, `condition_step.rs.md`, `iteration_step.rs.md`, `notification_step.rs.md`, `parallel_step.rs.md`, `subworkflow_step.rs.md`, `wait_step.rs.md`.

# Integration

```text
approved closed rule definitions and scoped typed evidence
   ↓
workflow / steps module surface
   ↓
deterministic eligibility and workflow handoff
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible workflow / steps module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RuleConflict`, `PredicateUnknown`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RuleId`, `Version`, `InputSnapshot`, `BranchId`, `Priority`, `WorkflowRef`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): The nine declared child kinds distinguish parallel_step from iteration_step; an authored completion_step label does not mark a run complete.

Case trace: [k](../../../AUTOMATION-ACCEPTANCE-163.md#k).

Apply [K](../../../AUTOMATION-ACCEPTANCE-163.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
