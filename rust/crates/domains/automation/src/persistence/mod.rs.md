# Ownership

This file owns the persistence module surface contract for Automation `persistence`. The planned target `src/persistence/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2353.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:2353](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L2353).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. Expose mapped local interfaces: `approval_repository.rs`, `atomic_transition_contract.rs`, `attempt_repository.rs`, `automation_repository.rs`, `checkpoint_repository.rs`, `execution_receipt_repository.rs`, `occurrence_repository.rs`, `pagination.rs`, `persistence_error.rs`, `query_contract.rs`, `run_repository.rs`, `schedule_repository.rs`, `step_repository.rs`, `transition_repository.rs`, `workflow_repository.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly approval_repository.rs, atomic_transition_contract.rs, attempt_repository.rs, automation_repository.rs, checkpoint_repository.rs, execution_receipt_repository.rs, occurrence_repository.rs, pagination.rs, persistence_error.rs, query_contract.rs, run_repository.rs, schedule_repository.rs, step_repository.rs, transition_repository.rs, workflow_repository.rs. Repository descriptor catalogue separates immutable record identity, declared schema and observed storage receipt, not actual reads/writes. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `approval_repository.rs.md`, `atomic_transition_contract.rs.md`, `attempt_repository.rs.md`, `automation_repository.rs.md`, `checkpoint_repository.rs.md`, `execution_receipt_repository.rs.md`, `occurrence_repository.rs.md`, `pagination.rs.md`, `persistence_error.rs.md`, `query_contract.rs.md`, `run_repository.rs.md`, `schedule_repository.rs.md`, `step_repository.rs.md`, `transition_repository.rs.md`, `workflow_repository.rs.md`.

# Integration

```text
original scoped request and independent durable outcomes
   ↓
persistence module surface
   ↓
bounded automation recovery and evidence
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible persistence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two synthetic records with same display title differ identity, preserve both and no storage claim.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#p`. This is design qualification only; execution and owner acceptance remain NotRun.
