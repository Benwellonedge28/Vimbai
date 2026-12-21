# Ownership

This file owns the workers module surface contract for Automation `workers`. The planned target `src/workers/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1456.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. Expose mapped local interfaces: `execution_lease.rs`, `fencing_token.rs`, `lease_acquisition.rs`, `lease_contract.rs`, `lease_expiry.rs`, `lease_release.rs`, `lease_renewal.rs`, `stale_worker_rejection.rs`, `worker_assignment.rs`, `worker_capabilities.rs`, `worker_eligibility.rs`, `worker_execution.rs`, `worker_failure.rs`, `worker_heartbeat.rs`, `worker_reassignment.rs`, `worker_reference.rs`. Importing a module is inert and gives no execution authority.

# Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
workers module surface
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible workers module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [N](../../AUTOMATION-ACCEPTANCE-163.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1456) declares this planned module, not an active implementation. Extend [N](../../AUTOMATION-ACCEPTANCE-163.md#n) using isolated synthetic fixtures only.

An inert worker admitted a schedule but has no owner application receipt. Report attempted only and do not issue a new retry identity or financial effect.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
