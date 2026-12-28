<!-- Recovery module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery module surface contract for Runtime `recovery`. The pinned owner design declares `src/recovery/mod.rs` at line 869.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Compose these declared local contracts: `checkpoint_binding`, `coordinator`, `crash_detection`, `integrity_binding`, `quarantine_binding`, `reconciliation`, `restart_plan`, `verification`. Module initialization must never be treated as authorization or successful domain execution. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect. Verify these unchanged named child design contracts: `checkpoint_binding.rs`, `coordinator.rs`, `crash_detection.rs`, `integrity_binding.rs`, `quarantine_binding.rs`, `reconciliation.rs`, `restart_plan.rs`, `verification.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
Qualified durable logs and recovery decisions
   ↓
Recovery module composition
   ↓
Runtime restart/reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible recovery work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by durable checkpoint, scoped operation ID and owner commit sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Pin safe fallback depth, retain immutable checkpoint and release local guards before owner lookup.

# Errors

Use typed DurabilityUnproven / RestoreBlocked / StaleAuthority / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `operation_id`, `last_checkpoint`, `owner_receipt`, `outcome`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Offline recovery and backup integrity (NotRun). On disconnect, allow permitted local draft while protected external effect remains unconfirmed. If original operation U committed at owner but reply was lost, resume checks by U and applies at most once. A backup with same manifest but failed isolated restore does not activate. Verify exact IDs, scope and owner states after restore, not just counts. Exercise `checkpoint_binding.rs`, `coordinator.rs`, `crash_detection.rs`, `integrity_binding.rs`, `quarantine_binding.rs`, `reconciliation.rs`, `restart_plan.rs`, `verification.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
