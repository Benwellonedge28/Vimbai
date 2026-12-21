<!-- Rebalancing; planned design only, no implementation claimed. -->

# Ownership

This file owns the rebalancing contract for Runtime `distributed/scaling`. Planned Rust target `src/distributed/scaling/rebalancing.rs`. See pinned design at source line 864. This contract does not claim the target is already implemented. The pinned owner design declares `src/distributed/scaling/rebalancing.rs` at line 1010.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Preserve operation ownership and qualifier across migration. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Approved capacity budget and deployment controls
   ↓
Rebalancing
   ↓
Runtime scaling decisions
~~~

# Scalability

No semantic limit is imposed on eligible distributed/scaling work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved scope, current fenced epoch and scoped original operation sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Keep per-peer resources bounded, check authority and locality at admission/effect, never retry by new identity.

# Errors

Use typed Partitioned / OwnershipStale / LocalityDenied / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scope`, `profile_rev`, `capacity`, `decision`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Fixture expected outcome: During synthetic loss of an owned peer, old epoch 12 must not write after approved promotion to 13. A successful transport response is not commit. Replication sent/received work does not allow unsafe failover without qualified applied/verified coverage. Deny proposed node outside approved residency even if capacity is free. Module assertion: When staged movement stops halfway, retain original owner and pending observations; a successful peer response does not establish migration completion.
