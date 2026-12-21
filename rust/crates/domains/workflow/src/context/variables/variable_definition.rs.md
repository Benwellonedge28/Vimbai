# Ownership

This file owns the variable definition contract for Workflow `context/variables`. The planned target `src/context/variables/variable_definition.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at pinned source line 1075.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Definitions are inert and only closed, revisioned approved internal business capabilities are eligible. No arbitrary scripts, shell, remote command runners, network execution, offensive actions or hidden side effects. Persist exact approved graph edition and reject unbounded or unqualified edges before admission. Preserve original variable definition and approved versioned capabilities. Unsupported source content remains inert and incompatible migration cannot overwrite history.

Changing a default produces a new definition edition without rewriting previously captured instance data.

# Integration

```text
approved typed process definitions and capability registry
   ↓
variable definition
   ↓
immutable workflow plan
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible variable definition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DefinitionInvalid`, `CycleUnqualified`, `CapabilityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DefinitionId`, `Revision`, `BookScope`, `StepId`, `CapabilityEdition`, `InputSchema`, `ApprovalRef`, `PlanStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Create instance I with default 2; publish default 3. I retains 2 and only a fresh instance can use 3.

Original acceptance context: Apply [A](../../../WORKFLOW-ACCEPTANCE-163.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
