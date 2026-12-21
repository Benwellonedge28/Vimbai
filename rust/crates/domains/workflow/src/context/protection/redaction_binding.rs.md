# Ownership

This file owns the redaction binding contract for Workflow `context/protection`. The planned target `src/context/protection/redaction_binding.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1094.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:1094](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1094).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Definitions are inert and only closed, revisioned approved internal business capabilities are eligible. No arbitrary scripts, shell, remote command runners, network execution, offensive actions or hidden side effects. Persist exact approved graph edition and reject unbounded or unqualified edges before admission. For redaction binding, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

**File-specific invariant:** Redaction review metadata links opaque representation and source revision to historical coverage label, no content or operational methods. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
approved typed process definitions and capability registry
   ↓
redaction binding
   ↓
immutable workflow plan
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible redaction binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Representation R1/v1 recorded redacted label, R1/v2 unknown; preserve distinctions without displaying data.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
