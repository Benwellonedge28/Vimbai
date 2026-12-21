# Ownership

This file owns the heterogeneous → fallback boundary within Runtime resources. Planned source; verified in [RUNTIME-DESIGN.md](../../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact repository placement verified against pinned master line 679; planned design only, not implementation evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Use equivalent CPU implementation only when admitted output semantics and idempotency are retained; report unsupported otherwise.

Reconciliation rule: An equivalent CPU fallback preserves the original key and output contract; unsupported fallback is not success.

# Integration

```text
Hardware observations, configured budgets and scoped demand
   ↓
Runtime resources/heterogeneous/fallback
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

File-specific proposed acceptance (NotRun): An accelerator-only text transform loses its backend; a CPU implementation with incompatible output version is refused.

IC88-06, IC88-14: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.
