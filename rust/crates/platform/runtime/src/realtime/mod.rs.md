<!-- Realtime module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the realtime module surface contract for Runtime `realtime`. The pinned owner design declares `src/realtime/mod.rs` at line 1194.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Compose these declared local contracts: `commit_notification`, `consistency_gate`, `execution_lane`, `freshness`, `projection_coordination`, `subscriptions_binding`. Module initialization must never be treated as authorization or successful domain execution. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect. Verify these unchanged named child design contracts: `commit_notification.rs`, `consistency_gate.rs`, `execution_lane.rs`, `freshness.rs`, `projection_coordination.rs`, `subscriptions_binding.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
Qualified owner commits and updates
   ↓
Realtime module composition
   ↓
Scoped real-time consumer views
~~~

# Scalability

No semantic limit is imposed on eligible realtime work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by durable checkpoint, scoped operation ID and owner commit sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Pin safe fallback depth, retain immutable checkpoint and release local guards before owner lookup.

# Errors

Use typed DurabilityUnproven / RestoreBlocked / StaleAuthority / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scope`, `operation_id`, `commit_ref`, `watermark`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Offline recovery and backup integrity (NotRun). On disconnect, allow permitted local draft while protected external effect remains unconfirmed. If original operation U committed at owner but reply was lost, resume checks by U and applies at most once. A backup with same manifest but failed isolated restore does not activate. Verify exact IDs, scope and owner states after restore, not just counts. Exercise `commit_notification.rs`, `consistency_gate.rs`, `execution_lane.rs`, `freshness.rs`, `projection_coordination.rs`, `subscriptions_binding.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
