<!-- Unresolved release operation for maintenance; planned design only, no implementation claimed. -->

# Ownership

This file owns unresolved release operation for maintenance. The pinned owner design declares `src/recovery/unresolved_release_operation.rs` at line 3135.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting.

# Invariants

Resolve original durable readiness decision and re-check current configuration before relying on it operationally.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Unresolved release operation for maintenance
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: MA80-05 (NotRun): Lose response after one stock issue and attempt to resume the repair offline. Expected: Query original issue at reconnection; do not issue parts again or assert installed/posted separately. MA80-14 (NotRun): Try to release while approval exists but reliable inspection or permit closure is unavailable. Expected: Keep pending and do not transition; display prerequisites without giving machinery-control instructions. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
