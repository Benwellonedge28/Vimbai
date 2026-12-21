<!-- Maintenance meter replacement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns meter replacement for maintenance.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Close prior device series and begin a new identity/effective calibration; never synthesize continuity.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Maintenance meter replacement contract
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

**Proposed; NotRun.** MA80-01 (NotRun): Receive meter values 998 then 3 on a device with verified rollover modulus 1000. Expected: Qualified delta is 5; without verified reset/rollover evidence, report disputed interval. MA80-07 (NotRun): Switch a component after quality inspection but before releasing equipment. Expected: Reject stale evidence bound to prior configuration and require applicable reinspection. Separate proposed negative fixture, NotRun: Two device series share a display label: require distinct source hardware record IDs and do not bridge counter deltas when owner evidence is missing.
