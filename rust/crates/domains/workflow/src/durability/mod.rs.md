# Ownership

This file owns the durability module surface contract for Workflow `durability`. The planned target `src/durability/mod.rs` appears in the [pinned master](../../WORKFLOW-DESIGN.md) at source line 2117.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2117](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2117).

# Does not own

This file does not own runtime engines, authorization grants, stock, payments, posting, banking, arbitrary external calls or execution of offensive workflows. It coordinates approved internal business steps only.

# Invariants

Use bounded native concurrency with structured lifetime and fencing. Offline actions are provisional. A checkpoint or agreement does not grant broader permission or prove owner effect; release local guards before owner lookup. Expose mapped local interfaces: `checkpoint_binding.rs`, `dispatch_intent.rs`, `durability_verification.rs`, `durable_transition.rs`, `durable_wait.rs`, `inbox_binding.rs`, `operation_receipt_binding.rs`, `outbox_binding.rs`, `projection_rebuild.rs`, `replay_binding.rs`, `transition_commit_binding.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly checkpoint_binding.rs, dispatch_intent.rs, durability_verification.rs, durable_transition.rs, durable_wait.rs, inbox_binding.rs, operation_receipt_binding.rs, outbox_binding.rs, projection_rebuild.rs, replay_binding.rs, transition_commit_binding.rs. Historic checkpoint, intent, transition, inbox and outbox observations remain distinct from independent owner effect. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `checkpoint_binding.rs.md`, `dispatch_intent.rs.md`, `durability_verification.rs.md`, `durable_transition.rs.md`, `durable_wait.rs.md`, `inbox_binding.rs.md`, `operation_receipt_binding.rs.md`, `outbox_binding.rs.md`, `projection_rebuild.rs.md`, `replay_binding.rs.md`, `transition_commit_binding.rs.md`.

# Integration

```text
qualified admission, checkpoint and current worker scope
   ↓
durability module surface
   ↓
bounded workflow orchestration and recovery
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible durability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RunId`, `OperationId`, `Scope`, `Fence`, `Partition`, `Checkpoint`, `OwnerReceipt`, `ResourceBudget`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G](../../WORKFLOW-ACCEPTANCE-163.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Outbox marker exists without delivery receipt, checkpoint marker exists without commit evidence; retain distinct observations.

Original acceptance trace: `rust/crates/domains/workflow/WORKFLOW-ACCEPTANCE-163.md#g`. This is design qualification only; execution and owner acceptance remain NotRun.
