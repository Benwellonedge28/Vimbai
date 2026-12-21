# Ownership

This file owns the application handler binding contract for Workflow `capabilities/binding`. The planned target `src/capabilities/binding/application_handler_binding.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1159.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:1159](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1159).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Definitions are inert and only closed, revisioned approved internal business capabilities are eligible. No arbitrary scripts, shell, remote command runners, network execution, offensive actions or hidden side effects. Persist exact approved graph edition and reject unbounded or unqualified edges before admission. For application handler binding, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

**File-specific invariant:** Application handler binding descriptor preserves declared interface and source edition without linking to a callable endpoint or running a handler. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
approved typed process definitions and capability registry
   ↓
application handler binding
   ↓
immutable workflow plan
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible application handler binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** H1/v1 and H1/v2 cite different catalogue IDs; preserve both and no actual handler.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
