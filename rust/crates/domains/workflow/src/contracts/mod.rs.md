# Ownership

This file owns the contracts module surface contract for Workflow `contracts`. The planned target `src/contracts/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 433.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:433](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L433).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Definitions are inert and only closed, revisioned approved internal business capabilities are eligible. No arbitrary scripts, shell, remote command runners, network execution, offensive actions or hidden side effects. Persist exact approved graph edition and reject unbounded or unqualified edges before admission. Expose mapped local interfaces: `action_provider.rs`, `authorisation_provider.rs`, `capability_provider.rs`, `clock_provider.rs`, `commands.rs`, `event_provider.rs`, `notification_provider.rs`, `operation_outcome.rs`, `participant_provider.rs`, `policy_provider.rs`, `queries.rs`, `repository.rs`, `runtime_provider.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly action_provider.rs, authorisation_provider.rs, capability_provider.rs, clock_provider.rs, commands.rs, event_provider.rs, notification_provider.rs, operation_outcome.rs, participant_provider.rs, policy_provider.rs, queries.rs, repository.rs, runtime_provider.rs. Declared provider and command interface descriptions preserve schema/evidence revisions, not live authority or transport. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `action_provider.rs.md`, `authorisation_provider.rs.md`, `capability_provider.rs.md`, `clock_provider.rs.md`, `commands.rs.md`, `event_provider.rs.md`, `notification_provider.rs.md`, `operation_outcome.rs.md`, `participant_provider.rs.md`, `policy_provider.rs.md`, `queries.rs.md`, `repository.rs.md`, `runtime_provider.rs.md`.

# Integration

```text
approved typed process definitions and capability registry
   ↓
contracts module surface
   ↓
immutable workflow plan
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DefinitionInvalid`, `CycleUnqualified`, `CapabilityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DefinitionId`, `Revision`, `BookScope`, `StepId`, `CapabilityEdition`, `InputSchema`, `ApprovalRef`, `PlanStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A](../../WORKFLOW-ACCEPTANCE-163.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two profiles same title distinct schema editions, no invocation.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#a`. This is design qualification only; execution and owner acceptance remain NotRun.
