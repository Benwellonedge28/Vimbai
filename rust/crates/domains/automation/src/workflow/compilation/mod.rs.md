# Ownership

This file owns the workflow / compilation module surface contract for Automation `workflow/compilation`. The planned target `src/workflow/compilation/mod.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 729.

Exact repository placement verified against [pinned master](../../../AUTOMATION-DESIGN.md) line 729 for `rust/crates/domains/automation/src/workflow/compilation/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Evaluate pure allowlisted predicates without arbitrary code. Stable priority and identity order; unresolved conflicting rules stop. A true predicate produces eligibility only, not action authority or completed effect; Workflow owns full approval and process graphs. Expose mapped local interfaces: `capability_resolution.rs`, `compiled_workflow.rs`, `dependency_resolution.rs`, `execution_plan.rs`, `graph_validation.rs`, `workflow_compiler.rs`. Importing a module is inert and gives no execution authority.

Reconciliation rule: The future inert facade exposes exactly these declared child interface descriptors: capability_resolution.rs, compiled_workflow.rs, dependency_resolution.rs, execution_plan.rs, graph_validation.rs, workflow_compiler.rs. Compilation interfaces describe declarative graph metadata and separate validation outcomes from execution. No import or enumeration performs an operation, grants rights or migrates active source.

Exact direct planned child contracts: `capability_resolution.rs.md`, `compiled_workflow.rs.md`, `dependency_resolution.rs.md`, `execution_plan.rs.md`, `graph_validation.rs.md`, `workflow_compiler.rs.md`.

# Integration

```text
approved closed rule definitions and scoped typed evidence
   ↓
workflow / compilation module surface
   ↓
deterministic eligibility and workflow handoff
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible workflow / compilation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RuleConflict`, `PredicateUnknown`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RuleId`, `Version`, `InputSnapshot`, `BranchId`, `Priority`, `WorkflowRef`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): The graph_validation child outcome may be unresolved while workflow_compiler descriptor exists; compiled_workflow must not claim runtime completion.

Case trace: [k](../../../AUTOMATION-ACCEPTANCE-163.md#k).

Apply [K](../../../AUTOMATION-ACCEPTANCE-163.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
