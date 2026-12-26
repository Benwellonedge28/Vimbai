# Ownership

This file owns the integrity module surface contract for Offline Sync `integrity`. The planned target `src/integrity/mod.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 1467.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1467](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1467).

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. Expose only these mapped local interfaces: `application_evidence_verification.rs`, `authority_evidence_verification.rs`, `batch_integrity.rs`, `checkpoint_integrity.rs`, `dependency_verification.rs`, `integrity_failure.rs`, `integrity_validation.rs`, `operation_digest_binding.rs`, `payload_digest_binding.rs`, `provenance_verification.rs`, `signature_verification_binding.rs`, `stream_integrity.rs`, `verification_context.rs`, `verification_result.rs`. Importing the module changes no authority or durable state.

**File-specific invariant:** Expose exactly these owner-local direct contracts: batch_integrity.rs, checkpoint_integrity.rs, integrity_failure.rs, integrity_validation.rs, operation_digest_binding.rs, payload_digest_binding.rs, stream_integrity.rs; complete declaration closure preserves interfaces and scope, not authorization issuance, current membership, execution or owner effect. Direct owner-local child contracts: `batch_integrity.rs.md`, `checkpoint_integrity.rs.md`, `integrity_failure.rs.md`, `integrity_validation.rs.md`, `operation_digest_binding.rs.md`, `payload_digest_binding.rs.md`, `stream_integrity.rs.md`.

# Integration

```text
qualified local checkpoints and frozen recovery inputs
   ↓
integrity module surface
   ↓
read-only restoration and restart verification
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible integrity module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [S06](../../OFFLINE-SYNC-ACCEPTANCE-167.md#s06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Proposed isolated interface-manifest fixture for src/integrity expects all 7 direct children. Omit stream_integrity.rs to obtain incomplete interface closure, then restore descriptor; closure alone grants no access or operation and runtime is NotRun.

Original acceptance trace: `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#s06`. This is design qualification only; execution and owner acceptance remain NotRun.
