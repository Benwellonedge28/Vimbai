# Ownership

This file owns the validation module surface contract for Automation `validation`. The planned target `src/validation/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2574.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Definitions are data for a closed approved set of internal business actions. No arbitrary scripts or live remote destinations, intrusion, offensive tasks, money movement or executing user-provided code. Defaults do not silently enable actions or grant rights. Keep effects scoped and permission-gated. Expose mapped local interfaces: `action_validation.rs`, `approval_validation.rs`, `authority_validation.rs`, `automation_validation.rs`, `compatibility_validation.rs`, `condition_validation.rs`, `cycle_validation.rs`, `dependency_validation.rs`, `expression_validation.rs`, `graph_validation.rs`, `idempotency_validation.rs`, `parameter_validation.rs`, `resource_validation.rs`, `schedule_validation.rs`, `trigger_validation.rs`, `validation_report.rs`, `workflow_validation.rs`. Importing a module is inert and gives no execution authority.

# Integration

```text
scoped authorized automation description and qualified capability metadata
   ↓
validation module surface
   ↓
inert allowed automation definitions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `DefinitionInvalid`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AutomationId`, `BookId`, `DefinitionEdition`, `CapabilityRef`, `Purpose`, `SchemaEdition`, `OwnerApproval`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Verify exactly 17 direct owner-local descriptor child names and no others. A synthetic validation report references an incomplete descriptor set and one missing dependency edition; retain unresolved status without approving, dispatching or executing anything. The facade is inert administrative composition; importing it does not trigger any operation.

Apply [J](../../AUTOMATION-ACCEPTANCE-163.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
