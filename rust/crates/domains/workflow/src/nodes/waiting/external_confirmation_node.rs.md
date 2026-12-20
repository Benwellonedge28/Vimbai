<!-- Workflow external confirmation node contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the external confirmation node contract for Workflow `nodes/waiting`. The planned target `src/nodes/waiting/external_confirmation_node.rs` appears in the pinned master at source line 598.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Pin graph and inputs. Deterministic branches choose only approved predicates, with explicit ambiguous/missing outcomes. Parallel joins require the selected qualifying branches, never count cancellation, timeout or skip as successful completion. Carry external confirmation node as an explicit nodes / waiting record within approved scope, keeping planned, acknowledged and independently applied states separate.

# Integration

~~~text
qualified graph, scoped inputs and typed owner evidence
   ↓
Workflow external confirmation node contract
   ↓
deterministic transition admission
~~~

# Scalability

No semantic limit is imposed on eligible external confirmation node work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BranchAmbiguous`, `JoinIncomplete`, `TransitionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `StepId`, `PlanRevision`, `ActivationId`, `TokenId`, `ExpectedRevision`, `InputEvidence`, `WaitStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Parallel nodes X and Y are selected; X confirms, Y times out. Join remains incomplete and cannot mark both complete. Reordered delivery never changes selection. Verify the external confirmation node result tracks its own scoped evidence; an unavailable owner result stays unresolved.
