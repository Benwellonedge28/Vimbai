<!-- Maintenance starts contract; planned design only, no implementation claimed. -->

# Ownership

This file owns starts for maintenance.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Retain stable event IDs; late duplicate snapshots cannot add start count.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Maintenance starts contract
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

**Proposed; NotRun.** MA80-01 (NotRun): Receive meter values 998 then 3 on a device with verified rollover modulus 1000. Expected: Qualified delta is 5; without verified reset/rollover evidence, report disputed interval. MA80-02 (NotRun): Submit a sensor reading that arrives after newer readings and conflicts with same source identity. Expected: Retain evidence and prevent stale overwrite; conflicting material data remain unresolved. Module-specific check: starts evidence preserves source edition and completeness; replay does not authorize a physical action.
