<!-- Src Distributed Discovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capability_discovery.rs`, `service_discovery.rs`. The pinned owner design declares `src/distributed/discovery/mod.rs` at line 941.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts: `capability_discovery`, `node_discovery`, `provider`, `service_discovery`. Module initialization must never be treated as authorization or successful domain execution. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect. Verify the declared composition of these previously qualified child contracts: `capability_discovery.rs`, `service_discovery.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized owned cluster inventory
   ↓
Src Distributed Discovery interface composition
   ↓
Eligible discovery results
~~~

# Scalability

No semantic limit is imposed on eligible distributed/discovery work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved scope, current fenced epoch and scoped original operation sequence. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Keep per-peer resources bounded, check authority and locality at admission/effect, never retry by new identity.

# Errors

Use typed Partitioned / OwnershipStale / LocalityDenied / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `node_ref`, `service_ref`, `provider_rev`, `scope`, `visibility`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Partition, scoped epoch and locality (NotRun). During synthetic loss of an owned peer, old epoch 12 must not write after approved promotion to 13. A successful transport response is not commit. Replication sent/received work does not allow unsafe failover without qualified applied/verified coverage. Deny proposed node outside approved residency even if capacity is free. For this module, compare closure over `capability_discovery.rs`, `service_discovery.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
