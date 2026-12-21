# Ownership

This file owns the revocation module surface contract for Offline Sync `revocation`. The planned target `src/revocation/mod.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 2059.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:2059](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2059).

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Recheck scope and authorization before effect or disclosure. Device possession, a cached session and backup restore cannot restore revoked authority. Delegate package protection to approved owners. Expose only these mapped local interfaces: `authority_epoch_change.rs`, `credential_revocation_binding.rs`, `membership_revocation_binding.rs`, `pending_operation_review.rs`, `replica_revocation_binding.rs`, `revocation_propagation.rs`, `revocation_reconciliation.rs`. Importing the module changes no authority or durable state.

**File-specific invariant:** Expose exactly these owner-local direct contracts: authority_epoch_change.rs, credential_revocation_binding.rs, membership_revocation_binding.rs, pending_operation_review.rs, replica_revocation_binding.rs, revocation_propagation.rs, revocation_reconciliation.rs; complete declaration closure preserves interfaces and scope, not authorization issuance, current membership, execution or owner effect. Direct owner-local child contracts: `authority_epoch_change.rs.md`, `credential_revocation_binding.rs.md`, `membership_revocation_binding.rs.md`, `pending_operation_review.rs.md`, `replica_revocation_binding.rs.md`, `revocation_propagation.rs.md`, `revocation_reconciliation.rs.md`.

# Integration

```text
current Tenancy and Access Control decisions and device evidence
   ↓
revocation module surface
   ↓
replication admission
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible revocation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleWriter`, `AuthorityRevoked`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `device_id`, `authority_revision`, `writer_epoch`, `session_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [S02](../../OFFLINE-SYNC-ACCEPTANCE-167.md#s02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Proposed isolated interface-manifest fixture for src/revocation expects all 7 direct children. Omit revocation_reconciliation.rs to obtain incomplete interface closure, then restore descriptor; closure alone grants no access or operation and runtime is NotRun.

Original acceptance trace: `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#s02`. This is design qualification only; execution and owner acceptance remain NotRun.
