<!-- Maintenance condition request contract; planned design only, no implementation claimed. -->

# Ownership

This file owns condition request for maintenance.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Qualify exact condition trigger at a compatible cut; stale readings cannot start unauthorized work.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Maintenance condition request contract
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

**Proposed; NotRun.** MA80-02 (NotRun): Submit a sensor reading that arrives after newer readings and conflicts with same source identity. Expected: Retain evidence and prevent stale overwrite; conflicting material data remain unresolved. MA80-03 (NotRun): Open identical requests twice from the same inspection finding. Expected: Return one durable request/converted work order; extra caller references do not multiply work. Module-specific check: condition request evidence preserves source edition and completeness; replay does not authorize a physical action.
