<!-- Runtime recovery verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery verification contract for Runtime `availability/disaster_recovery`. Planned Rust target `src/availability/disaster_recovery/recovery_verification.rs`. See pinned design at source line 751. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Compare restored identities, scopes and available operations, not byte integrity alone. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Approved store/backup and recovery evidence
   ↓
Runtime recovery verification contract
   ↓
Runtime recovery readiness
~~~

# Scalability

No semantic limit is imposed on eligible availability/disaster recovery work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by durable checkpoint, scoped operation ID and owner commit sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Pin safe fallback depth, retain immutable checkpoint and release local guards before owner lookup.

# Errors

Use typed DurabilityUnproven / RestoreBlocked / StaleAuthority / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `plan_ref`, `backup_ref`, `scope`, `checkpoint`, `qualification`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** **Offline recovery and backup integrity (NotRun).** On disconnect, allow permitted local draft while protected external effect remains unconfirmed. If original operation U committed at owner but reply was lost, resume checks by U and applies at most once. A backup with same manifest but failed isolated restore does not activate. Verify exact IDs, scope and owner states after restore, not just counts. Verify the recovery verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
