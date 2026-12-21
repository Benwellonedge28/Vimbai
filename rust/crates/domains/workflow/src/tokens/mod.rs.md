# Ownership

This file owns the tokens module surface contract for Workflow `tokens`. The planned target `src/tokens/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 798.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Pin graph and inputs. Deterministic branches choose only approved predicates, with explicit ambiguous/missing outcomes. Parallel joins require the selected qualifying branches, never count cancellation, timeout or skip as successful completion. Expose mapped local interfaces: `process_token.rs`, `token_activation.rs`, `token_cancellation.rs`, `token_consumption.rs`, `token_fork.rs`, `token_identity.rs`, `token_invariants.rs`, `token_merge.rs`, `token_reconciliation.rs`, `token_registry.rs`, `token_scope.rs`, `token_waiting.rs`. Importing a module is inert and gives no execution authority.

Token facade preserves original graph revision and distinguishes proposed token descriptors from recorded outcomes.

# Integration

```text
qualified graph, scoped inputs and typed owner evidence
   ↓
tokens module surface
   ↓
deterministic transition admission
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible tokens module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BranchAmbiguous`, `JoinIncomplete`, `TransitionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `StepId`, `PlanRevision`, `ActivationId`, `TokenId`, `ExpectedRevision`, `InputEvidence`, `WaitStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic token descriptors refer to separate review paths with same display label; neither yields an applied transition receipt.

Apply [B](../../WORKFLOW-ACCEPTANCE-163.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
