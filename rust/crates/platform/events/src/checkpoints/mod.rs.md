# Ownership

This file owns the checkpoints module surface contract for Events `checkpoints`. The planned target `src/checkpoints/mod.rs` appears in the [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1256.

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Bind accepted event append and required dispatch intent to a qualified persistence guarantee. Sequence is per promised partition/scope, not globally inferred from timestamps. Never treat broker relay success as authoritative record or reuse missing sequence numbers silently. Expose only declared child interfaces: `checkpoint_commit.rs`, `checkpoint_conflict.rs`, `checkpoint_identity.rs`, `checkpoint_recovery.rs`, `checkpoint_repository.rs`, `checkpoint_validation.rs`, `checkpoint_verification.rs`, `checkpoint_version.rs`, `consumer_checkpoint.rs`, `partition_offset.rs`, `stream_offset.rs`. Import does not render, publish, transmit or grant access.

Preserve scope-specific durable checkpoint and observed stream position as distinct records.

# Integration

```text
approved scoped publish operation and storage owner
   ↓
checkpoints module surface
   ↓
durable event and dispatch coordination
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible checkpoints module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DurabilityUnproven`, `SequenceGap`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `EventId`, `Scope`, `Partition`, `Sequence`, `StoreCommit`, `OutboxRef`, `Cursor`, `Watermark`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A stream reports position 16 while confirmed checkpoint remains 12; view shows checkpoint 12 and observed position 16.

Apply [B](../../EVENTS-ACCEPTANCE-156.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
