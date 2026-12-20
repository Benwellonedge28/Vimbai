<!-- Peer to peer / peer reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the peer reconciliation contract for Offline Sync `peer_to_peer/reconciliation`. The planned target `src/peer_to_peer/reconciliation/peer_reconciliation.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 1806.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation. No protected effect is executed here.

# Invariants

Recheck scope and authorization before effect or disclosure. Device possession, a cached session and backup restore cannot restore revoked authority. Delegate package protection to approved owners. For peer reconciliation, bind the peer to peer / reconciliation record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Keep locally recorded, staged, independently accepted and historical states distinct. This companion cannot initiate sync, replication, or owner effects.

# Integration

~~~text
current Tenancy and Access Control decisions and device evidence
   ↓
Peer to peer / peer reconciliation
   ↓
replication admission
~~~

# Scalability

No semantic limit is imposed on eligible peer reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleWriter`, `AuthorityRevoked`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `device_id`, `authority_revision`, `writer_epoch`, `session_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/peer_to_peer/reconciliation/peer_reconciliation.rs, use an isolated fixture for this contract: For peer reconciliation, bind the peer to peer / reconciliation record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
