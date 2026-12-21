<!-- Maintenance partial unavailability contract; planned design only, no implementation claimed. -->

# Ownership

This file owns partial unavailability for maintenance.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Separately report degraded service capacity instead of counting it as fully available or failed.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Maintenance partial unavailability contract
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

**Proposed; NotRun.** MA80-08 (NotRun): Open downtime from 10:00 to 12:00 for test and 11:00 to 13:00 for repair. Expected: Three hours unavailable, not four, at this scope; preserve both contributing reasons. Module-specific check: partial unavailability evidence preserves source edition and completeness; replay does not authorize a physical action.
