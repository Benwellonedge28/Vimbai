# Ownership

This file owns the federation contract for Data `distributed`. The planned target `src/distributed/federation.rs` appears in the [pinned master](../../DATA-DESIGN.md) at source line 627.

Exact owning design pin: [rust/crates/domains/data/DATA-DESIGN.md:627](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/data/DATA-DESIGN.md#L627).

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation.

# Invariants

Verify actual archive content and cross-references before cutover. Backup job finished is not proof of recoverability; restore is not writer activation. Preserve original histories and ambiguous outcomes. For federation, respect current verified Book scope and approved owner interface; avoid stale or broader disclosure. Data presence or a local process does not grant access.

**File-specific invariant:** Federated evidence retains owner partition and incomplete coverage without claiming a complete archive.

# Integration

```text
verified data snapshots and durable restore checkpoints
   ↓
federation
   ↓
isolated restore and authorized activation owners
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible federation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveIncomplete`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `manifest_edition`, `source_scope`, `restore_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [D03](../../DATA-ACCEPTANCE-176.md#d03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy partitions A and B; B absent leaves coverage incomplete even when A is restored.

Original acceptance trace: `rust/crates/domains/data/DATA-ACCEPTANCE-176.md#d03`. This is design qualification only; execution and owner acceptance remain NotRun.
