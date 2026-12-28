# Ownership

This file owns the provider contract for Runtime `distributed/discovery`. Planned Rust target `src/distributed/discovery/provider.rs`. See pinned [design](../../../RUNTIME-DESIGN.md) at source line 945. This contract does not claim the target is already implemented.

Exact planned location: [pinned master](../../../RUNTIME-DESIGN.md) line 945; design only, not implementation or execution evidence.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Use existing scoped discovery interface and status. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

Reconciliation rule: Discovery provider catalogue retains supplied identity and status observation, distinct from discovered inventory or actual availability.

# Integration

```text
Authorized owned cluster inventory
   ↓
provider
   ↓
Eligible discovery results
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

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

File-specific proposed acceptance (NotRun): Two provider descriptors share label but distinct IDs and revision; preserve independent historical records without querying anything.

Apply [D147-E](../../../RUNTIME-ACCEPTANCE-147.md#d147-e) (NotRun). Fence losing epoch and isolate network acknowledgement, provider availability and actual commit. Exercise the stated invariant and assert exact original operation behavior.
