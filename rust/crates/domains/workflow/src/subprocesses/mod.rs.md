# Ownership

This file owns the subprocesses module surface contract for Workflow `subprocesses`. The planned target `src/subprocesses/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 1402.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Pin graph and inputs. Deterministic branches choose only approved predicates, with explicit ambiguous/missing outcomes. Parallel joins require the selected qualifying branches, never count cancellation, timeout or skip as successful completion. Expose mapped local interfaces: `cancellation_propagation.rs`, `child_completion.rs`, `child_failure.rs`, `child_process_reference.rs`, `compensation_propagation.rs`, `embedded_subprocess.rs`, `event_subprocess.rs`, `input_mapping.rs`, `multi_instance_subprocess.rs`, `output_mapping.rs`, `parent_process_reference.rs`, `recursion_policy.rs`, `reusable_subprocess.rs`, `subprocess_definition.rs`, `subprocess_instance.rs`. Importing a module is inert and gives no execution authority.

The subprocess facade preserves the child scope, parent linkage and separately observed outcomes.

# Integration

```text
qualified graph, scoped inputs and typed owner evidence
   ↓
subprocesses module surface
   ↓
deterministic transition admission
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible subprocesses module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BranchAmbiguous`, `JoinIncomplete`, `TransitionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `StepId`, `PlanRevision`, `ActivationId`, `TokenId`, `ExpectedRevision`, `InputEvidence`, `WaitStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A child review is completed while its parent status is absent; report the child result without claiming the parent completed.

Apply [B](../../WORKFLOW-ACCEPTANCE-163.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
