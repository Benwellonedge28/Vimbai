# Ownership

This file owns the foundation module surface contract for Automation `foundation`. The planned target `src/foundation/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 469.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Definitions are data for a closed approved set of internal business actions. No arbitrary scripts or live remote destinations, intrusion, offensive tasks, money movement or executing user-provided code. Defaults do not silently enable actions or grant rights. Keep effects scoped and permission-gated. Expose mapped local interfaces: `action_id.rs`, `approval_id.rs`, `attempt_id.rs`, `automation_id.rs`, `duration.rs`, `execution_mode.rs`, `execution_scope.rs`, `execution_status.rs`, `extensions.rs`, `failure_class.rs`, `identifiers.rs`, `invariants.rs`, `legacy.rs`, `occurrence_id.rs`, `references.rs`, `result.rs`, `revision.rs`, `run_id.rs`, `step_id.rs`, `step_instance_id.rs`, `task_id.rs`, `timestamps.rs`, `trigger_id.rs`, `version.rs`, `workflow_id.rs`, `workflow_version_id.rs`. Importing a module is inert and gives no execution authority.

# Integration

```text
scoped authorized automation description and qualified capability metadata
   ↓
foundation module surface
   ↓
inert allowed automation definitions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `DefinitionInvalid`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AutomationId`, `BookId`, `DefinitionEdition`, `CapabilityRef`, `Purpose`, `SchemaEdition`, `OwnerApproval`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [J](../../AUTOMATION-ACCEPTANCE-163.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L469) declares this planned module, not an active implementation. Extend [J](../../AUTOMATION-ACCEPTANCE-163.md#j) using isolated synthetic fixtures only.

Distinguish draft task definition, approved revision and admitted occurrence when composing local automation. No code execution or external owner work happens at import.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
