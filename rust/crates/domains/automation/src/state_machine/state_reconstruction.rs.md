<!-- State machine / state reconstruction; planned design only, no implementation claimed. -->

# Ownership

This file owns the state reconstruction contract for Automation `state_machine`. The planned target `src/state_machine/state_reconstruction.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1300.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects. No protected effect is executed here.

# Invariants

Evaluate pure allowlisted predicates without arbitrary code. Stable priority and identity order; unresolved conflicting rules stop. A true predicate produces eligibility only, not action authority or completed effect; Workflow owns full approval and process graphs. For state reconstruction, pin accepted graph and ordered eligible inputs. Missing token, stale result or unknown qualifier cannot be promoted to a completed transition. This is inert administrative evidence or status only. No action runs, no work is enqueued, and no protected outcome is inferred.

# Integration

~~~text
approved closed rule definitions and scoped typed evidence
   ↓
State machine / state reconstruction
   ↓
deterministic eligibility and workflow handoff
~~~

# Scalability

No semantic limit is imposed on eligible state reconstruction work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RuleConflict`, `PredicateUnknown`, `PlanUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RuleId`, `Version`, `InputSnapshot`, `BranchId`, `Priority`, `WorkflowRef`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/state_machine/state_reconstruction.rs, use an isolated fixture for this contract: For state reconstruction, pin accepted graph and ordered eligible inputs. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
