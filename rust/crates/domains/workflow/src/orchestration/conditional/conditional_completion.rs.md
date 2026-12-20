<!-- Orchestration / conditional completion; planned design only, no implementation claimed. -->

# Ownership

This file owns the conditional completion contract for Workflow `orchestration/conditional`. The planned target `src/orchestration/conditional/conditional_completion.rs` appears in the [pinned master](../../../WORKFLOW-DESIGN.md) at source line 1283.

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only. No protected effect is executed here.

# Invariants

Only specifically approved internal business interfaces may receive scoped requests. No arbitrary remote calls, executable payload, actual transfers or offensive flows. Simulation, requested, accepted, applied and independently confirmed are distinct. Accounting and Ledger Services own financial outcomes. For conditional completion, pin accepted graph and ordered eligible inputs. Missing token, stale result or unknown qualifier cannot be promoted to a completed transition. Record or project local review/task history only; no workflow execution, scheduling effect, granting access, or external communication follows.

# Integration

~~~text
approved exact scoped intent and qualified internal owner capability
   ↓
Orchestration / conditional completion
   ↓
step evidence and independent outcome reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible conditional completion work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `InstanceId`, `StepId`, `ExpectedRevision`, `CapabilityRef`, `OwnerReceipt`, `OutcomeKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/orchestration/conditional/conditional_completion.rs, use an isolated fixture for this contract: For conditional completion, pin accepted graph and ordered eligible inputs. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
