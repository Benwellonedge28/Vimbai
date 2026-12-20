<!-- Decisions / incomplete information; planned design only, no implementation claimed. -->

# Ownership

This file owns the incomplete information contract for Workflow `decisions/evaluation`. The planned target `src/decisions/evaluation/incomplete_information.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1048.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only. No protected effect is executed here.

# Invariants

Pin graph and inputs. Deterministic branches choose only approved predicates, with explicit ambiguous/missing outcomes. Parallel joins require the selected qualifying branches, never count cancellation, timeout or skip as successful completion. Carry incomplete information as an explicit decisions / evaluation record within approved scope, keeping planned, acknowledged and independently applied states separate. Record or project local review/task history only; no workflow execution, scheduling effect, granting access, or external communication follows.

# Integration

~~~text
qualified graph, scoped inputs and typed owner evidence
   ↓
Decisions / incomplete information
   ↓
deterministic transition admission
~~~

# Scalability

No semantic limit is imposed on eligible incomplete information work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BranchAmbiguous`, `JoinIncomplete`, `TransitionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `StepId`, `PlanRevision`, `ActivationId`, `TokenId`, `ExpectedRevision`, `InputEvidence`, `WaitStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/decisions/evaluation/incomplete_information.rs, use an isolated fixture for this contract: Carry incomplete information as an explicit decisions / evaluation record within approved scope, keeping planned, acknowledged and independently applied states separate. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
