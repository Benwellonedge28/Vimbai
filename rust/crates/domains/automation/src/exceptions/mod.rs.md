# Ownership

This file owns the exceptions module surface contract for Automation `exceptions`. The planned target `src/exceptions/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1731.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. Expose mapped local interfaces: `automation_exception.rs`, `escalation_acknowledgement.rs`, `escalation_condition.rs`, `escalation_deadline.rs`, `escalation_history.rs`, `escalation_level.rs`, `escalation_policy.rs`, `escalation_recipient_reference.rs`, `escalation_request.rs`, `exception_classification.rs`, `exception_context.rs`, `exception_evidence.rs`, `exception_history.rs`, `exception_quarantine.rs`, `exception_resolution.rs`, `exception_type.rs`. Importing a module is inert and gives no execution authority.

# Integration

```text
original scoped request and independent durable outcomes
   ↓
exceptions module surface
   ↓
bounded automation recovery and evidence
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible exceptions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1731) declares this planned module, not an active implementation. Extend [P](../../AUTOMATION-ACCEPTANCE-163.md#p) using isolated synthetic fixtures only.

An inert local attempt lost reply after commit. Mark exception as unknown pending lookup, then recover original outcome once instead of scheduling a second effect.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
