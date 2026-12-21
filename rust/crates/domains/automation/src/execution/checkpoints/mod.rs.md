# Ownership

This file owns the execution / checkpoints module surface contract for Automation `execution/checkpoints`. The planned target `src/execution/checkpoints/mod.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 1277.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1277](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1277).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Admit only qualified internal business actions with allowed typed parameters and current reviewed authority. No arbitrary remote endpoints, command execution, ledger posting or transfers by Automation, live external communications or offensive actions. Runtime completion cannot mint domain effect receipt. Expose mapped local interfaces: `checkpoint_manifest.rs`, `checkpoint_resume.rs`, `checkpoint_validation.rs`, `execution_checkpoint.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade exposes exactly these declared child interface descriptors: checkpoint_manifest.rs, checkpoint_resume.rs, checkpoint_validation.rs, execution_checkpoint.rs. Checkpoint identity, recorded marker and historical resume observation remain distinct from any new operation. No import or enumeration performs an operation, grants rights or migrates active source. Direct owner-local child contracts: `checkpoint_manifest.rs.md`, `checkpoint_resume.rs.md`, `checkpoint_validation.rs.md`, `execution_checkpoint.rs.md`.

# Integration

```text
explicitly approved scoped dispatch and qualified internal adapter
   ↓
execution / checkpoints module surface
   ↓
observed step execution and independent owner outcome
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible execution / checkpoints module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionUnqualified`, `OwnerReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `TaskId`, `Scope`, `RunId`, `CapabilityEdition`, `ExpectedRevision`, `OwnerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [N](../../../AUTOMATION-ACCEPTANCE-163.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** C1 last confirmed, C2 incomplete; keep C1 and C2 separate, resumed status absent.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#n`. This is design qualification only; execution and owner acceptance remain NotRun.
