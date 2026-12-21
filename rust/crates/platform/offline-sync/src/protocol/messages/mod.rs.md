# Ownership

This file owns the protocol / messages module surface contract for Offline Sync `protocol/messages`. The planned target `src/protocol/messages/mod.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 602.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:602](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L602).

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. Expose only these mapped local interfaces: `acknowledgement.rs`, `checkpoint_exchange.rs`, `conflict_report.rs`, `handshake.rs`, `inventory.rs`, `missing_operations.rs`, `operation_batch.rs`, `resume_request.rs`, `termination.rs`. Importing the module changes no authority or durable state.

**File-specific invariant:** Expose exactly these owner-local direct contracts: acknowledgement.rs, checkpoint_exchange.rs, conflict_report.rs, handshake.rs, inventory.rs, missing_operations.rs, operation_batch.rs, resume_request.rs, termination.rs; complete declaration closure preserves interfaces and scope, not authorization issuance, current membership, execution or owner effect. Direct owner-local child contracts: `acknowledgement.rs.md`, `checkpoint_exchange.rs.md`, `conflict_report.rs.md`, `handshake.rs.md`, `inventory.rs.md`, `missing_operations.rs.md`, `operation_batch.rs.md`, `resume_request.rs.md`, `termination.rs.md`.

# Integration

```text
approved Book protocol edition and scoped peer declaration
   ↓
protocol / messages module surface
   ↓
sync session admission
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible protocol / messages module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [S01](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Proposed isolated interface-manifest fixture for src/protocol/messages expects all 9 direct children. Omit termination.rs to obtain incomplete interface closure, then restore descriptor; closure alone grants no access or operation and runtime is NotRun.

Original acceptance trace: `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#s01`. This is design qualification only; execution and owner acceptance remain NotRun.
