<!-- Decisions / conflicting decisions; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped conflicting decisions administrative record or status rule. Carry conflicting decisions as an explicit decisions / evaluation record within approved scope, keeping planned, acknowledged and independently applied states separate.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only. No external action execution is within this companion.

# Invariants

Pin graph and inputs. Deterministic branches choose only approved predicates, with explicit ambiguous/missing outcomes. Parallel joins require the selected qualifying branches, never count cancellation, timeout or skip as successful completion. Carry conflicting decisions as an explicit decisions / evaluation record within approved scope, keeping planned, acknowledged and independently applied states separate. This boundary outputs only a local administrative record, status or inert evidence reference. Retain rejection and stale decision as explicit states; no record is authority to run another operation.

# Integration

~~~text
qualified graph, scoped inputs and typed owner evidence
   ↓
Decisions / conflicting decisions
   ↓
Authorized internal review or read-only status consumer; source context: deterministic transition admission
~~~

# Scalability

No semantic limit is imposed on eligible conflicting decisions work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BranchAmbiguous`, `JoinIncomplete`, `TransitionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `StepId`, `PlanRevision`, `ActivationId`, `TokenId`, `ExpectedRevision`, `InputEvidence`, `WaitStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use inert fixtures to exercise this named rule: Carry conflicting decisions as an explicit decisions / evaluation record within approved scope, keeping planned, acknowledged and independently applied states separate. Assert the allowed administrative output and a violating alternative without communications, posting or any external action.
