# Ownership

This file owns the recovery module surface contract for Automation `recovery`. The planned target `src/recovery/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1672.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. Expose mapped local interfaces: `authoritative_receipt_lookup.rs`, `conflicting_result.rs`, `duplicate_effect.rs`, `expired_worker.rs`, `interrupted_checkpoint.rs`, `interrupted_dispatch.rs`, `interrupted_execution.rs`, `missing_receipt.rs`, `operation_status_query.rs`, `orphaned_execution.rs`, `pending_operation.rs`, `reconciliation_context.rs`, `reconciliation_decision.rs`, `reconciliation_evidence.rs`, `reconciliation_request.rs`, `recovery_admission.rs`, `recovery_context.rs`, `recovery_plan.rs`, `recovery_report.rs`, `recovery_resume.rs`, `uncertain_outcome.rs`. Importing a module is inert and gives no execution authority.

# Integration

```text
original scoped request and independent durable outcomes
   ↓
recovery module surface
   ↓
bounded automation recovery and evidence
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `OriginalPayloadConflict`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `Fence`, `ExpectedRevision`, `SourceSequence`, `ImmutablePayload`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P](../../AUTOMATION-ACCEPTANCE-163.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1672) declares this planned module, not an active implementation. Extend [P](../../AUTOMATION-ACCEPTANCE-163.md#p) using isolated synthetic fixtures only.

After local commit loses reply, look up original identity and keep one result. A stale ownership revision cannot finalize the replacement worker's task.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
