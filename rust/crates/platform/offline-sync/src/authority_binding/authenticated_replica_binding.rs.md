# Ownership

This file owns the authenticated replica binding contract for Offline Sync `authority_binding`. The planned target `src/authority_binding/authenticated_replica_binding.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 2028.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:2028](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L2028).

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Recheck scope and authorization before effect or disclosure. Device possession, a cached session and backup restore cannot restore revoked authority. Delegate package protection to approved owners. For authenticated replica binding, distinguish duplicate from divergent revision and keep all competing evidenced variants until approved resolution. Incomplete replica views do not imply absence or deletion.

**File-specific invariant:** Replica identity provenance and current authority are separate. A verified replica descriptor from prior edition cannot qualify protected application under changed owner scope.

# Integration

```text
current Tenancy and Access Control decisions and device evidence
   ↓
authenticated replica binding
   ↓
replication admission
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible authenticated replica binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Toy replica R1 has prior verified identity and current revoked scope marker. Expect provisional record retained and protected apply refused, no transfer.

Original acceptance trace: `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#s02`. This is design qualification only; execution and owner acceptance remain NotRun.
