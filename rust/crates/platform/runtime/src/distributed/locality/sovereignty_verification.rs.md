<!-- Runtime sovereignty verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the sovereignty verification contract for Runtime `distributed/locality`. Planned Rust target `src/distributed/locality/sovereignty_verification.rs`. See pinned design at source line 934. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Verify considered placement and independently qualified scopes before activation. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Approved jurisdiction/policy and data classification
   ↓
Runtime sovereignty verification
   ↓
Placement qualification
~~~

# Scalability

No semantic limit is imposed on eligible distributed/locality work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved scope, current fenced epoch and scoped original operation sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Keep per-peer resources bounded, check authority and locality at admission/effect, never retry by new identity.

# Errors

Use typed Partitioned / OwnershipStale / LocalityDenied / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scope`, `locality_ref`, `policy_rev`, `decision`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** **Partition, scoped epoch and locality (NotRun).** During synthetic loss of an owned peer, old epoch 12 must not write after approved promotion to 13. A successful transport response is not commit. Replication sent/received work does not allow unsafe failover without qualified applied/verified coverage. Deny proposed node outside approved residency even if capacity is free. Separately verify this sovereignty verification read model reports unavailable rather than making an unqualified owner result appear complete.
