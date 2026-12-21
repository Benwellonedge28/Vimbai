# Ownership

This file owns the designer module surface contract for Workflow `designer`. The planned target `src/designer/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2465.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Definitions are inert and only closed, revisioned approved internal business capabilities are eligible. No arbitrary scripts, shell, remote command runners, network execution, offensive actions or hidden side effects. Persist exact approved graph edition and reject unbounded or unqualified edges before admission. Expose mapped local interfaces: `condition_configuration.rs`, `definition_preview.rs`, `designer_capability_catalogue.rs`, `designer_definition.rs`, `designer_projection.rs`, `form_configuration.rs`, `node_catalogue.rs`, `participant_configuration.rs`, `publication_request.rs`, `transition_configuration.rs`, `validation_feedback.rs`. Importing a module is inert and gives no execution authority.

A designer preview exposes the frozen graph and editing draft version without modifying the registered process.

# Integration

```text
approved typed process definitions and capability registry
   ↓
designer module surface
   ↓
immutable workflow plan
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible designer module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DefinitionInvalid`, `CycleUnqualified`, `CapabilityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DefinitionId`, `Revision`, `BookScope`, `StepId`, `CapabilityEdition`, `InputSchema`, `ApprovalRef`, `PlanStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Design draft D3 shows proposed node N while registered D2 has no N; preview records N only in D3.

Apply [A](../../WORKFLOW-ACCEPTANCE-163.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
