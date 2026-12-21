# Ownership

This file owns the checkpoint contract for Data `pipelines/execution`. The planned target `src/pipelines/execution/checkpoint.rs` appears in the [pinned master](../../../DATA-DESIGN.md) at source line 372.

Exact owning design pin: [rust/crates/domains/data/DATA-DESIGN.md:372](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/data/DATA-DESIGN.md#L372).

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation.

# Invariants

Do not normalize missing or rejected amounts to zero. Query NotRun, executed with no rows and verified numeric zero are different, with exact row-level accounting. Continue only the verified scoped range and original operation. A checkpoint may attest durable progress but never grants authority or proves an unrelated financial effect.

**File-specific invariant:** Checkpoint records distinguish staged progress from confirmed durable publication.

# Integration

```text
authorized source batch and approved transformation edition
   ↓
checkpoint
   ↓
qualified warehouse query and reviewed consumers
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible checkpoint work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteCoverage`, `TransformUnqualified`, `QueryNotExecuted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_batch_id`, `row_id`, `transform_edition`, `quality_kind`, `query_execution_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [D02](../../../DATA-ACCEPTANCE-176.md#d02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy batch 3 staged without commit receipt leaves durable checkpoint at batch 2.

Original acceptance trace: `rust/crates/domains/data/DATA-ACCEPTANCE-176.md#d02`. This is design qualification only; execution and owner acceptance remain NotRun.
