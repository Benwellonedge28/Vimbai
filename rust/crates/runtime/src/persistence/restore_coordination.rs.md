<!-- Runtime restore coordination contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the restore coordination contract for Runtime `persistence`. Planned Rust target `src/persistence/restore_coordination.rs`. See pinned design at source line 763. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Restore into isolated state through owner restore procedure and verify before activation. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Authorized durable store providers
   ↓
Runtime restore coordination contract
   ↓
Storage readiness and coordination
~~~

# Scalability

No semantic limit is imposed on eligible persistence work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by durable checkpoint, scoped operation ID and owner commit sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Pin safe fallback depth, retain immutable checkpoint and release local guards before owner lookup.

# Errors

Use typed DurabilityUnproven / RestoreBlocked / StaleAuthority / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `store_ref`, `scope`, `migration_rev`, `durability`, `status`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** **Offline recovery and backup integrity (NotRun).** On disconnect, allow permitted local draft while protected external effect remains unconfirmed. If original operation U committed at owner but reply was lost, resume checks by U and applies at most once. A backup with same manifest but failed isolated restore does not activate. Verify exact IDs, scope and owner states after restore, not just counts. Verify the restore coordination result tracks its own scoped evidence; an unavailable owner result stays unresolved.
