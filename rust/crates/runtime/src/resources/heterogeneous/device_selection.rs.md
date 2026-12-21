# Ownership

This file owns the heterogeneous → device selection boundary within Runtime resources. Planned source; verified in [RUNTIME-DESIGN.md](../../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact repository placement verified against pinned master line 676; planned design only, not implementation evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Choose among eligible devices by ranked resource policy with stable tie-breaking; no selection may override owner semantics.

Reconciliation rule: Rank eligible compatible devices by the pinned revision and stable tie-breaker.

# Integration

```text
Hardware observations, configured budgets and scoped demand
   ↓
Runtime resources/heterogeneous/device_selection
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

File-specific proposed acceptance (NotRun): Two equally-ranked devices support an ordinary text sort; arrival order reverses, but the same stable eligible device is selected.

IC88-06, IC88-14: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.
