# Ownership

This file owns the synchronisation module surface contract for Automation `synchronisation`. The planned target `src/synchronisation/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2458.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:2458](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L2458).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. Expose mapped local interfaces: `approval_change.rs`, `authority_conflict.rs`, `checkpoint_change.rs`, `duplicate_execution.rs`, `execution_change.rs`, `occurrence_conflict.rs`, `outcome_reconciliation.rs`, `revision_conflict.rs`, `schedule_change.rs`, `synchronisation_contract.rs`, `synchronisation_evidence.rs`, `workflow_change.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly approval_change.rs, authority_conflict.rs, checkpoint_change.rs, duplicate_execution.rs, execution_change.rs, occurrence_conflict.rs, outcome_reconciliation.rs, revision_conflict.rs, schedule_change.rs, synchronisation_contract.rs, synchronisation_evidence.rs, workflow_change.rs. Source revision and conflict evidence records remain distinct from synchronization or changes to authority. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `approval_change.rs.md`, `authority_conflict.rs.md`, `checkpoint_change.rs.md`, `duplicate_execution.rs.md`, `execution_change.rs.md`, `occurrence_conflict.rs.md`, `outcome_reconciliation.rs.md`, `revision_conflict.rs.md`, `schedule_change.rs.md`, `synchronisation_contract.rs.md`, `synchronisation_evidence.rs.md`, `workflow_change.rs.md`.

# Integration

```text
original scoped request and independent durable outcomes
   ↓
synchronisation module surface
   ↓
bounded automation recovery and evidence
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible synchronisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** O1 has contradictory historical review refs, preserve conflict and no mutation.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
