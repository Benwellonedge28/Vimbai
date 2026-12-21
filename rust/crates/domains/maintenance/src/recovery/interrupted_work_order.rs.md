<!-- Maintenance interrupted work order contract; planned design only, no implementation claimed. -->

# Ownership

This file owns interrupted work order for maintenance.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Query original work and any owner effects before resuming; never turn incomplete history into closed order.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Maintenance interrupted work order contract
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

**Proposed; NotRun.** MA80-05 (NotRun): Lose response after one stock issue and attempt to resume the repair offline. Expected: Query original issue at reconnection; do not issue parts again or assert installed/posted separately. MA80-06 (NotRun): Technician completes repair while inspector rejects the acceptance test. Expected: Keep completion evidence, block qualified release and retain defect/rework. Module-specific check: interrupted work order evidence preserves source edition and completeness; replay does not authorize a physical action.
