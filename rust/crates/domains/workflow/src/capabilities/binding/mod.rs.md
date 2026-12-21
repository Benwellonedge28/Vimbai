# Ownership

This file owns the capabilities / binding module surface contract for Workflow `capabilities/binding`. The planned target `src/capabilities/binding/mod.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1158.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:1158](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1158).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Definitions are inert and only closed, revisioned approved internal business capabilities are eligible. No arbitrary scripts, shell, remote command runners, network execution, offensive actions or hidden side effects. Persist exact approved graph edition and reject unbounded or unqualified edges before admission. Expose mapped local interfaces: `application_handler_binding.rs`, `automation_handler_binding.rs`, `capability_resolution.rs`, `external_adapter_binding.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: application_handler_binding.rs, automation_handler_binding.rs, capability_resolution.rs, external_adapter_binding.rs. Declared adapter/interface and catalogue-resolution references remain inert and versioned, not runtime connectors. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `application_handler_binding.rs.md`, `automation_handler_binding.rs.md`, `capability_resolution.rs.md`, `external_adapter_binding.rs.md`.

# Integration

```text
approved typed process definitions and capability registry
   ↓
capabilities / binding module surface
   ↓
immutable workflow plan
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible capabilities / binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Declared application and automation bindings have distinct schema editions; no handler called.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
