<!-- Capabilities / capability filter; planned design only, no implementation claimed. -->

# Ownership

This file owns the capability filter contract for Workflow `capabilities/discovery`. The planned target `src/capabilities/discovery/capability_filter.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1145.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only. No protected effect is executed here.

# Invariants

Definitions are inert and only closed, revisioned approved internal business capabilities are eligible. No arbitrary scripts, shell, remote command runners, network execution, offensive actions or hidden side effects. Persist exact approved graph edition and reject unbounded or unqualified edges before admission. For capability filter, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status. Record or project local review/task history only; no workflow execution, scheduling effect, granting access, or external communication follows.

# Integration

~~~text
approved typed process definitions and capability registry
   ↓
Capabilities / capability filter
   ↓
immutable workflow plan
~~~

# Scalability

No semantic limit is imposed on eligible capability filter work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DefinitionInvalid`, `CycleUnqualified`, `CapabilityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DefinitionId`, `Revision`, `BookScope`, `StepId`, `CapabilityEdition`, `InputSchema`, `ApprovalRef`, `PlanStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/capabilities/discovery/capability_filter.rs, use an isolated fixture for this contract: For capability filter, accept only an owned approved business capability with typed input. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
