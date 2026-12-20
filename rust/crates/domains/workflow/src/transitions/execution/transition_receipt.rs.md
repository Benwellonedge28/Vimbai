<!-- Transition Receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns the transition receipt contract for Workflow `transitions/execution`. The pinned owner design declares `src/transitions/execution/transition_receipt.rs` at line 648.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Pin graph and inputs. Deterministic branches choose only approved predicates, with explicit ambiguous/missing outcomes. Parallel joins require the selected qualifying branches, never count cancellation, timeout or skip as successful completion. For transition receipt, pin accepted graph and ordered eligible inputs. Missing token, stale result or unknown qualifier cannot be promoted to a completed transition.

# Integration

~~~text
qualified graph, scoped inputs and typed owner evidence
   ↓
Transition Receipt
   ↓
deterministic transition admission
~~~

# Scalability

No semantic limit is imposed on eligible transition receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BranchAmbiguous`, `JoinIncomplete`, `TransitionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `StepId`, `PlanRevision`, `ActivationId`, `TokenId`, `ExpectedRevision`, `InputEvidence`, `WaitStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Parallel nodes X and Y are selected; X confirms, Y times out. Join remains incomplete and cannot mark both complete. Reordered delivery never changes selection. For the transition receipt boundary, assert the named invariant without changing owner state; record missing coverage separately.
