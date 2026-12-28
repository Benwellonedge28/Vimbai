<!-- Local execution; planned design only, no implementation claimed. -->

# Ownership

This file owns the local execution contract for Runtime `offline`. Planned Rust target `src/offline/local_execution.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 1105. This contract does not claim the target is already implemented. The pinned owner design declares `src/offline/local_execution.rs` at line 1105.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Permitted local draft remains provisional without qualified durable owner effect and scoped original reconciliation. Run only allowed scoped local work with explicit provisional status. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Local state and approved Offline Sync authority
   ↓
Local execution
   ↓
Runtime offline execution
~~~

# Scalability

No semantic limit is imposed on eligible offline work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by durable checkpoint, scoped operation ID and owner commit sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Pin safe fallback depth, retain immutable checkpoint and release local guards before owner lookup.

# Errors

Use typed DurabilityUnproven / RestoreBlocked / StaleAuthority / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scope`, `operation_id`, `cache_rev`, `authority_ref`, `state`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Archived integration scenario: Offline recovery and backup integrity (NotRun). On disconnect, allow permitted local draft while protected external effect remains unconfirmed. If original operation U committed at owner but reply was lost, resume checks by U and applies at most once. A backup with same manifest but failed isolated restore does not activate. Verify exact IDs, scope and owner states after restore, not just counts. Isolated module check: Prepare toy operation while disconnected, then restore virtual connection. Draft remains pending until exactly matching owner state is observed.
