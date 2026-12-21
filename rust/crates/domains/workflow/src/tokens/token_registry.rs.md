# Ownership

This file owns the token registry contract for Workflow `tokens`. The planned target `src/tokens/token_registry.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at pinned source line 801.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Pin graph and inputs. Deterministic branches choose only approved predicates, with explicit ambiguous/missing outcomes. Parallel joins require the selected qualifying branches, never count cancellation, timeout or skip as successful completion. For token registry, pin accepted graph and ordered eligible inputs. Missing token, stale result or unknown qualifier cannot be promoted to a completed transition.

Resolve token under exact process scope and generation while retaining historical tombstones or consumed status for replay.

# Integration

```text
qualified graph, scoped inputs and typed owner evidence
   ↓
token registry
   ↓
deterministic transition admission
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible token registry work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BranchAmbiguous`, `JoinIncomplete`, `TransitionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InstanceId`, `StepId`, `PlanRevision`, `ActivationId`, `TokenId`, `ExpectedRevision`, `InputEvidence`, `WaitStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Current T at generation G2 and G1 consumed. Live lookup must not use G1; historical G1 still returns consumed, not silently absent.

Original acceptance context: Apply [B](../../WORKFLOW-ACCEPTANCE-163.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
