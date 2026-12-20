<!-- Src Decisions Tables interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `decision_input.rs`, `decision_output.rs`, `decision_rule.rs`, `decision_table.rs`, `decision_table_validation.rs`. The pinned owner design declares `src/decisions/tables/mod.rs` at line 1035.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Pin graph and inputs. Deterministic branches choose only approved predicates, with explicit ambiguous/missing outcomes. Parallel joins require the selected qualifying branches, never count cancellation, timeout or skip as successful completion. Expose mapped local interfaces: `decision_input.rs`, `decision_output.rs`, `decision_rule.rs`, `decision_table.rs`, `decision_table_validation.rs`, `hit_policy.rs`. Importing a module is inert and gives no execution authority. Verify the declared composition of these previously qualified child contracts: `decision_input.rs`, `decision_output.rs`, `decision_rule.rs`, `decision_table.rs`, `decision_table_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified graph, scoped inputs and typed owner evidence
   ↓
Src Decisions Tables interface composition
   ↓
deterministic transition admission
~~~

# Scalability

No semantic limit is imposed on eligible decisions / tables module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BranchAmbiguous`, `JoinIncomplete`, `TransitionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `StepId`, `PlanRevision`, `ActivationId`, `TokenId`, `ExpectedRevision`, `InputEvidence`, `WaitStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Parallel nodes X and Y are selected; X confirms, Y times out. Join remains incomplete and cannot mark both complete. Reordered delivery never changes selection. For this module, compare closure over `decision_input.rs`, `decision_output.rs`, `decision_rule.rs`, `decision_table.rs`, `decision_table_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
