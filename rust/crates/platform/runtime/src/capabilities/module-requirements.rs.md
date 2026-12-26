# Ownership

This file owns the requirements contract for Runtime `capabilities`. Planned Rust target `src/capabilities/requirements.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 409. This contract does not claim the target is already implemented.

Exact repository placement verified against pinned master line 409; planned design only, not implementation evidence. The owner-local companion is named module-requirements.rs.md solely for the existing repository safety scanner; the planned Rust target remains requirements.rs.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Declare required vs optional capabilities and degradation behavior. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

Reconciliation rule: Capability requirement record carries requested revision and qualified dependency evidence distinct from readiness.

# Integration

```text
Verified runtime and adapter descriptors
   ↓
requirements
   ↓
Capability admission
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

# Scalability

No semantic limit is imposed on eligible capabilities work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by dependency topology, config epoch and stable scoped instance identity. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Validate startup before allocating and unwind only actual owned resources in reverse dependency order.

# Errors

Use typed ConfigInvalid / CapabilityMissing / DependencyUnavailable / ScopedOperationDenied outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `capability_ref`, `scope`, `version`, `qualification`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

File-specific proposed acceptance (NotRun): A local report declares codec revision 2 while installed record is revision 1; capability remains unqualified.

Apply [D147-A](../../RUNTIME-ACCEPTANCE-147.md#d147-a) (NotRun). Vary dependency qualification while the process lives; do not mark it ready on first successful connection. Exercise the stated invariant and assert exact original operation behavior.
