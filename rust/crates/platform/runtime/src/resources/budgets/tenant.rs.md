# Ownership

This file owns the budgets → tenant boundary within Runtime resources. Planned source; verified in [RUNTIME-DESIGN.md](../../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact repository placement verified against pinned master line 659; planned design only, not implementation evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Apply tenant and global claims in one decision; report constrained scope without exposing other tenants' use.

Reconciliation rule: Charge each accepted reservation to its own tenant budget, never debit another tenant.

# Integration

```text
Hardware observations, configured budgets and scoped demand
   ↓
Runtime resources/budgets/tenant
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

File-specific proposed acceptance (NotRun): Tenant A is at 15/20 bytes and requests 12; tenant B has 20 free, but A growth fails without B charge.

IC88-06: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.
