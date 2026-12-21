# Ownership

This file owns the capabilities / discovery module surface contract for Workflow `capabilities/discovery`. The planned target `src/capabilities/discovery/mod.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1143.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:1143](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1143).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Definitions are inert and only closed, revisioned approved internal business capabilities are eligible. No arbitrary scripts, shell, remote command runners, network execution, offensive actions or hidden side effects. Persist exact approved graph edition and reject unbounded or unqualified edges before admission. Expose mapped local interfaces: `book_capability_binding.rs`, `capability_discovery.rs`, `capability_filter.rs`, `entitlement_binding.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly book_capability_binding.rs, capability_discovery.rs, capability_filter.rs, entitlement_binding.rs. Capability catalogue fields retain declaration, version and entitlement profile references without granting rights or live discovery. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `book_capability_binding.rs.md`, `capability_discovery.rs.md`, `capability_filter.rs.md`, `entitlement_binding.rs.md`.

# Integration

```text
approved typed process definitions and capability registry
   ↓
capabilities / discovery module surface
   ↓
immutable workflow plan
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible capabilities / discovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** C1/v1 and C1/v2 different schema refs, entitlement unknown. No invitation or action.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
