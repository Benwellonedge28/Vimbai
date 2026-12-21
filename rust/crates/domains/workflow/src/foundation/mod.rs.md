# Ownership

This file owns the foundation module surface contract for Workflow `foundation`. The planned target `src/foundation/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 399.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Definitions are inert and only closed, revisioned approved internal business capabilities are eligible. No arbitrary scripts, shell, remote command runners, network execution, offensive actions or hidden side effects. Persist exact approved graph edition and reject unbounded or unqualified edges before admission. Expose mapped local interfaces: `book_context.rs`, `causation.rs`, `correlation.rs`, `execution_context.rs`, `identifiers.rs`, `invariants.rs`, `organisation_context.rs`, `participant_context.rs`, `provenance.rs`, `validation.rs`, `version.rs`, `workflow_context.rs`, `workflow_scope.rs`. Importing a module is inert and gives no execution authority.

The foundation facade retains typed process identity and scope across inert graph and context descriptions.

# Integration

```text
approved typed process definitions and capability registry
   ↓
foundation module surface
   ↓
immutable workflow plan
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DefinitionInvalid`, `CycleUnqualified`, `CapabilityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DefinitionId`, `Revision`, `BookScope`, `StepId`, `CapabilityEdition`, `InputSchema`, `ApprovalRef`, `PlanStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two process definitions share P1 as display label in different Books; a context read for Book A yields only A's scoped reference.

Apply [A](../../WORKFLOW-ACCEPTANCE-163.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
