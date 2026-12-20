<!-- Runtime service binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the service binding contract for Runtime `synchronisation`. Planned Rust target `src/synchronisation/service_binding.rs`. See pinned design at source line 930. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Delegate conflict/replication semantics to Offline Sync rather than host. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Offline Sync owner streams
   ↓
Runtime service binding
   ↓
Runtime synchronisation orchestration
~~~

# Scalability

No semantic limit is imposed on eligible synchronisation work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by durable checkpoint, scoped operation ID and owner commit sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Pin safe fallback depth, retain immutable checkpoint and release local guards before owner lookup.

# Errors

Use typed DurabilityUnproven / RestoreBlocked / StaleAuthority / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scope`, `operation_id`, `checkpoint`, `owner_revision`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** **Offline recovery and backup integrity (NotRun).** On disconnect, allow permitted local draft while protected external effect remains unconfirmed. If original operation U committed at owner but reply was lost, resume checks by U and applies at most once. A backup with same manifest but failed isolated restore does not activate. Verify exact IDs, scope and owner states after restore, not just counts. Separately verify this service binding read model reports unavailable rather than making an unqualified owner result appear complete.
