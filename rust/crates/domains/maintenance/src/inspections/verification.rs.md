<!-- Maintenance verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns verification for maintenance.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting; no equipment control, hazardous procedures, direct financial posting, external filing or external dispatch.

# Invariants

Preserve this isolated record and its scoped provenance. Resolve all mandatory criteria and effective authorization; unknown state blocks qualified verification.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Maintenance verification contract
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

**Proposed; NotRun.** MA80-06 (NotRun): Technician completes repair while inspector rejects the acceptance test. Expected: Keep completion evidence, block qualified release and retain defect/rework. MA80-14 (NotRun): Try to release while approval exists but reliable inspection or permit closure is unavailable. Expected: Keep pending and do not transition; display prerequisites without giving machinery-control instructions. Separate proposed negative fixture, NotRun: One required owner outcome is unknown while others pass: show unresolved verification, not acceptance or return to use.
