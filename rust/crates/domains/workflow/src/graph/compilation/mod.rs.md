# Ownership

This file owns the graph / compilation module surface contract for Workflow `graph/compilation`. The planned target `src/graph/compilation/mod.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 534.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:534](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L534).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Definitions are inert and only closed, revisioned approved internal business capabilities are eligible. No arbitrary scripts, shell, remote command runners, network execution, offensive actions or hidden side effects. Persist exact approved graph edition and reject unbounded or unqualified edges before admission. Expose mapped local interfaces: `compilation_receipt.rs`, `dependency_index.rs`, `execution_plan.rs`, `graph_compiler.rs`, `transition_index.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: compilation_receipt.rs, dependency_index.rs, execution_plan.rs, graph_compiler.rs, transition_index.rs. Compilation describes declaration, source revision and candidate plan artifact reference, without runtime execution. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `compilation_receipt.rs.md`, `dependency_index.rs.md`, `execution_plan.rs.md`, `graph_compiler.rs.md`, `transition_index.rs.md`.

# Integration

```text
approved typed process definitions and capability registry
   ↓
graph / compilation module surface
   ↓
immutable workflow plan
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible graph / compilation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DefinitionInvalid`, `CycleUnqualified`, `CapabilityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DefinitionId`, `Revision`, `BookScope`, `StepId`, `CapabilityEdition`, `InputSchema`, `ApprovalRef`, `PlanStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A](../../../WORKFLOW-ACCEPTANCE-163.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Compiled descriptor for graph v1 remains pinned when graph v2 adds a node, no tasks started.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
