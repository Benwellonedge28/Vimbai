# Ownership

This file owns the authority binding module surface contract for Offline Sync `authority_binding`. The planned target `src/authority_binding/mod.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 2025.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:2025](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2025).

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Recheck scope and authorization before effect or disclosure. Device possession, a cached session and backup restore cannot restore revoked authority. Delegate package protection to approved owners. Expose only these mapped local interfaces: `authenticated_actor_binding.rs`, `authenticated_replica_binding.rs`, `book_scope_binding.rs`, `offline/`, `organisation_scope_binding.rs`, `permission_binding.rs`, `security_decision_binding.rs`, `sync_authority_context.rs`, `validation/`. Importing the module changes no authority or durable state.

**File-specific invariant:** Expose exactly these owner-local direct contracts: authenticated_actor_binding.rs, authenticated_replica_binding.rs, book_scope_binding.rs, offline/mod.rs, organisation_scope_binding.rs, permission_binding.rs, security_decision_binding.rs, sync_authority_context.rs, validation/mod.rs; complete declaration closure preserves interfaces and scope, not authorization issuance, current membership, execution or owner effect. Direct owner-local child contracts: `authenticated_actor_binding.rs.md`, `authenticated_replica_binding.rs.md`, `book_scope_binding.rs.md`, `offline/mod.rs.md`, `organisation_scope_binding.rs.md`, `permission_binding.rs.md`, `security_decision_binding.rs.md`, `sync_authority_context.rs.md`, `validation/mod.rs.md`.

# Integration

```text
current Tenancy and Access Control decisions and device evidence
   ↓
authority binding module surface
   ↓
replication admission
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible authority binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Proposed isolated interface-manifest fixture for src/authority_binding expects all 9 direct children. Omit validation/mod.rs to obtain incomplete interface closure, then restore descriptor; closure alone grants no access or operation and runtime is NotRun.

Original acceptance trace: `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#s02`. This is design qualification only; execution and owner acceptance remain NotRun.
