# Ownership

This file owns the template instantiation contract for Workflow `templates`. The planned target `src/templates/template_instantiation.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at pinned source line 1770.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Definitions are inert and only closed, revisioned approved internal business capabilities are eligible. No arbitrary scripts, shell, remote command runners, network execution, offensive actions or hidden side effects. Persist exact approved graph edition and reject unbounded or unqualified edges before admission. Carry template instantiation as an explicit templates record within approved scope, keeping planned, acknowledged and independently applied states separate.

Retain binding to exact registered template and validated ordinary business parameters before creating a proposed local definition; instantiating is not publishing or running.

# Integration

```text
approved typed process definitions and capability registry
   ↓
template instantiation
   ↓
immutable workflow plan
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible template instantiation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DefinitionInvalid`, `CycleUnqualified`, `CapabilityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DefinitionId`, `Revision`, `BookScope`, `StepId`, `CapabilityEdition`, `InputSchema`, `ApprovalRef`, `PlanStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Use template T/r1 with period June and two declared fields to create a draft. Missing required period blocks instantiation; correct draft still creates no live task.

Original acceptance context: Apply [A](../../WORKFLOW-ACCEPTANCE-163.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
