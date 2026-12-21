# Ownership

This file owns the outbox / dispatch module surface contract for Events `outbox/dispatch`. The planned target `src/outbox/dispatch/mod.rs` appears in the [pinned master](../../../PLATFORM-EVENTS-DESIGN.md) at source line 754.

Exact owning design pin: [rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:754](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L754).

# Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

# Invariants

Bind accepted event append and required dispatch intent to a qualified persistence guarantee. Sequence is per promised partition/scope, not globally inferred from timestamps. Never treat broker relay success as authoritative record or reuse missing sequence numbers silently. Expose only declared child interfaces: `dispatch_attempt.rs`, `dispatch_claim.rs`, `dispatch_fencing.rs`, `dispatch_receipt.rs`, `pending_dispatch.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** The future inert facade enumerates exactly dispatch_attempt.rs, dispatch_claim.rs, dispatch_fencing.rs, dispatch_receipt.rs, pending_dispatch.rs. Outbox intent and historical relay attempt/acknowledgement evidence are separate from actual transport or business processing. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `dispatch_attempt.rs.md`, `dispatch_claim.rs.md`, `dispatch_fencing.rs.md`, `dispatch_receipt.rs.md`, `pending_dispatch.rs.md`.

# Integration

```text
approved scoped publish operation and storage owner
   ↓
outbox / dispatch module surface
   ↓
durable event and dispatch coordination
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible outbox / dispatch module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DurabilityUnproven`, `SequenceGap`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `EventId`, `Scope`, `Partition`, `Sequence`, `StoreCommit`, `OutboxRef`, `Cursor`, `Watermark`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [B](../../../EVENTS-ACCEPTANCE-156.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** O1 pending marker and D1 relay label but no processing evidence; preserve both, no dispatch.

Original acceptance trace: `rust/crates/platform/events/EVENTS-ACCEPTANCE-156.md#b`. This is design qualification only; execution and owner acceptance remain NotRun.
