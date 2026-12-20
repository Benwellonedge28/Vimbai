<!-- Recovery / interrupted transition; planned design only, no implementation claimed. -->

# Ownership

This file owns the interrupted transition contract for Workflow `recovery/interrupted`. The planned target `src/recovery/interrupted/interrupted_transition.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 2275.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only. No protected effect is executed here.

# Invariants

Cancellation stops future uncommitted work; it cannot erase already applied effects. Any approved corrective action is a separate original-linked owned effect. Resolve unknown outcome before retry or compensation under current authority, and never speculate. For interrupted transition, pin accepted graph and ordered eligible inputs. Missing token, stale result or unknown qualifier cannot be promoted to a completed transition. Record or project local review/task history only; no workflow execution, scheduling effect, granting access, or external communication follows.

# Integration

~~~text
original scoped operation and externally owned decision evidence
   ↓
Recovery / interrupted transition
   ↓
durable recovery and controlled reversals
~~~

# Scalability

No semantic limit is imposed on eligible interrupted transition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `CompensationBlocked`, `CancellationPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `StepId`, `Scope`, `ExpectedRevision`, `CompensationPolicy`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/recovery/interrupted/interrupted_transition.rs, use an isolated fixture for this contract: For interrupted transition, pin accepted graph and ordered eligible inputs. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
