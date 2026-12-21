# Ownership

This file owns the workflow module surface contract for Automation `workflow`. The planned target `src/workflow/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 696.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:696](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L696).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Evaluate pure allowlisted predicates without arbitrary code. Stable priority and identity order; unresolved conflicting rules stop. A true predicate produces eligibility only, not action authority or completed effect; Workflow owns full approval and process graphs. Expose mapped local interfaces: `compilation/`, `composition/`, `steps/`, `workflow.rs`, `workflow_builder.rs`, `workflow_definition.rs`, `workflow_edge.rs`, `workflow_graph.rs`, `workflow_input.rs`, `workflow_node.rs`, `workflow_output.rs`, `workflow_policy.rs`, `workflow_version.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: compilation/mod.rs, composition/mod.rs, steps/mod.rs, workflow.rs, workflow_builder.rs, workflow_definition.rs, workflow_edge.rs, workflow_graph.rs, workflow_input.rs, workflow_node.rs, workflow_output.rs, workflow_policy.rs, workflow_version.rs. Workflow catalogue preserves authored definition and compiled descriptor metadata apart from realized execution and observed owner state. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `compilation/mod.rs.md`, `composition/mod.rs.md`, `steps/mod.rs.md`, `workflow.rs.md`, `workflow_builder.rs.md`, `workflow_definition.rs.md`, `workflow_edge.rs.md`, `workflow_graph.rs.md`, `workflow_input.rs.md`, `workflow_node.rs.md`, `workflow_output.rs.md`, `workflow_policy.rs.md`, `workflow_version.rs.md`.

# Integration

```text
approved closed rule definitions and scoped typed evidence
   ↓
workflow module surface
   ↓
deterministic eligibility and workflow handoff
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible workflow module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RuleConflict`, `PredicateUnknown`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RuleId`, `Version`, `InputSnapshot`, `BranchId`, `Priority`, `WorkflowRef`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [K](../../AUTOMATION-ACCEPTANCE-163.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Workflow W1/v1 and W1/v2 have separate graph descriptions, no execution outcome.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#k`. This is design qualification only; execution and owner acceptance remain NotRun.
