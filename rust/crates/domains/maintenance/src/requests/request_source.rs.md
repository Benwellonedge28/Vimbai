<!-- Maintenance request source contract; planned design only, no implementation claimed. -->

# Ownership

This file owns request source for maintenance.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Track inspection finding, scheduled occurrence or operator observation without claiming all are equally qualified.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Maintenance request source contract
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

**Proposed; NotRun.** MA80-03 (NotRun): Open identical requests twice from the same inspection finding. Expected: Return one durable request/converted work order; extra caller references do not multiply work. Module-specific check: request source evidence preserves source edition and completeness; replay does not authorize a physical action.
