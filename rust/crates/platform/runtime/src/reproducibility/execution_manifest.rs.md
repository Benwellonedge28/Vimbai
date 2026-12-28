<!-- Execution manifest; planned design only, no implementation claimed. -->

# Ownership

This file owns the execution manifest contract for Runtime `reproducibility`. The pinned owner design declares `src/reproducibility/execution_manifest.rs` at line 1276.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

A replay manifest records exact synthetic input/config editions and expected order; presence does not qualify an old run. Bind original input IDs, versions and qualified source provenance. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Approved runtime profiles and durable decisions
   ↓
Execution manifest
   ↓
Deterministic replay contracts
~~~

# Scalability

No semantic limit is imposed on eligible reproducibility work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by durable checkpoint, scoped operation ID and owner commit sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Pin safe fallback depth, retain immutable checkpoint and release local guards before owner lookup.

# Errors

Use typed DurabilityUnproven / RestoreBlocked / StaleAuthority / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `manifest_ref`, `scope`, `operation_id`, `edition`, `result`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Archived integration scenario: **Offline recovery and backup integrity (NotRun).** On disconnect, allow permitted local draft while protected external effect remains unconfirmed. If original operation U committed at owner but reply was lost, resume checks by U and applies at most once. A backup with same manifest but failed isolated restore does not activate. Verify exact IDs, scope and owner states after restore, not just counts. Isolated module check: Two local runs have the same workload name on editions R2 and R3; only R2 satisfies the R2 manifest without explicit compatibility.
