<!-- Maintenance interrupted inspection contract; planned design only, no implementation claimed. -->

# Ownership

This file owns interrupted inspection for maintenance.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Retain tested and untested criterion scope, resuming only under still-valid configuration and permission.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Maintenance interrupted inspection contract
   ↓
authorized technical, safety oversight or reporting consumer
~~~

# Scalability

No semantic limit is imposed on authorized historical records or native-currency evidence. Use stable pagination and configurable budgets.

# Determinism

Freeze exact scope, record versions, date basis, currency, policy and witness identities. Replay at the original cut.

# Resource safety

Use Safe Rust. Bound work and allocations by execution budgets, maintain checkpoints and release transient resources on cancellation.

# Errors

Distinguish invalid, missing, unauthorized, conflicting, unsupported, stale and unknown outcomes. Never claim an unobserved financial effect.

# Serialization

Use versioned exact monetary codecs and canonical scope/identity and evidence bindings. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** MA80-06 (NotRun): Technician completes repair while inspector rejects the acceptance test. Expected: Keep completion evidence, block qualified release and retain defect/rework. MA80-07 (NotRun): Switch a component after quality inspection but before releasing equipment. Expected: Reject stale evidence bound to prior configuration and require applicable reinspection. Module-specific check: interrupted inspection evidence preserves source edition and completeness; replay does not authorize a physical action.
