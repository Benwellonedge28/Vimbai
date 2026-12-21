<!-- Maintenance dimensional inspection contract; planned design only, no implementation claimed. -->

# Ownership

This file owns dimensional inspection for maintenance.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Keep native measurement and tolerance basis; missing reading is not within tolerance.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Maintenance dimensional inspection contract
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

**Proposed; NotRun.** MA80-06 (NotRun): Technician completes repair while inspector rejects the acceptance test. Expected: Keep completion evidence, block qualified release and retain defect/rework. MA80-13 (NotRun): Read complete operating telemetry with measured zero usage, then omit the feed entirely. Expected: First return verified zero; second return missing coverage and no measured usage. Separate proposed negative fixture, NotRun: Recorded tolerance is available but measurement observation is missing: return incomplete, never within tolerance.
