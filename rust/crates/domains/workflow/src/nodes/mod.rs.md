# Ownership

This file owns the nodes module surface contract for Workflow `nodes`. The planned target `src/nodes/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 559.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:559](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L559).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Pin graph and inputs. Deterministic branches choose only approved predicates, with explicit ambiguous/missing outcomes. Parallel joins require the selected qualifying branches, never count cancellation, timeout or skip as successful completion. Expose mapped local interfaces: `composite/`, `control/`, `lifecycle/`, `node_configuration.rs`, `node_definition.rs`, `node_registry.rs`, `node_type.rs`, `tasks/`, `waiting/`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: composite/mod.rs, control/mod.rs, lifecycle/mod.rs, node_configuration.rs, node_definition.rs, node_registry.rs, node_type.rs, tasks/mod.rs, waiting/mod.rs. Node catalogue distinguishes declared types, identity and descriptor version from realized task results. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `composite/mod.rs.md`, `control/mod.rs.md`, `lifecycle/mod.rs.md`, `node_configuration.rs.md`, `node_definition.rs.md`, `node_registry.rs.md`, `node_type.rs.md`, `tasks/mod.rs.md`, `waiting/mod.rs.md`.

# Integration

```text
qualified graph, scoped inputs and typed owner evidence
   ↓
nodes module surface
   ↓
deterministic transition admission
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible nodes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BranchAmbiguous`, `JoinIncomplete`, `TransitionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `StepId`, `PlanRevision`, `ActivationId`, `TokenId`, `ExpectedRevision`, `InputEvidence`, `WaitStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [B](../../WORKFLOW-ACCEPTANCE-163.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two authored nodes with same title, one task-type and one non-task type, retain exact node kinds.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#b`. This is design qualification only; execution and owner acceptance remain NotRun.
