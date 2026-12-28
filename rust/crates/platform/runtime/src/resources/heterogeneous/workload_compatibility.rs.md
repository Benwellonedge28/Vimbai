# Ownership

This file owns the heterogeneous → workload compatibility boundary within Runtime resources. Planned source; verified in [RUNTIME-DESIGN.md](../../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact planned location: [pinned master](../../../RUNTIME-DESIGN.md) line 677; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Require exactness constraints before selecting numeric implementations; never approximate Money under pressure.

Reconciliation rule: Compatibility report retains requested workload contract and observed capability revision; no implicit guarantee.

# Integration

```text
Hardware observations, configured budgets and scoped demand
   ↓
Runtime resources/heterogeneous/workload_compatibility
   ↓
Admission, executors and shutdown coordinator
```

# Scalability

No semantic limit is imposed on scope count or historical allocation volume. Enforce scoped, configurable resource admission before retaining work; offer continuation where applicable.

# Determinism

Use checked quantities and effective policy; observed hardware capacity affects timing only. Preserve unresolved state when required evidence is missing.

# Resource safety

Use Safe Rust, scoped ownership and fallible reservation. Hold no lock across an external wait. Release resources exactly once and keep recovery evidence past worker exit.

# Errors

Use the resources error vocabulary as applicable: ResourceUnknown, CapacityUnavailable, StaleReservation, UnsupportedCapability. Do not convert an unknown owner outcome into a successful result or automatic replay.

# Serialization

Use a versioned record when crossing a process boundary: scope, resource kind, quantity and unit, reservation generation and observation provenance. Encode absence separately from zero, empty, or confirmed failure; no native execution handle on the wire.

# Testing

Historical named case `IC88-06` (NotRun), verified [catalogue](../../../RUNTIME-DESIGN.md) line 2509.

File-specific proposed acceptance (NotRun): Mock workload requires exact result and observed capability is approximate; report incompatible, no selected execution.

IC88-06, IC88-14: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.
