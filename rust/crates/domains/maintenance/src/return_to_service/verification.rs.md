<!-- Verification for maintenance; planned design only, no implementation claimed. -->

# Ownership

This file owns verification for maintenance. The pinned owner design declares `src/return_to_service/verification.rs` at line 1952.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting.

# Invariants

Ensure all mandatory proofs share current configuration and no disqualifying evidence remains.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Verification for maintenance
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

**Proposed; NotRun.** Exercise the exact archived revision’s named fixtures: MA80-06 (NotRun): Technician completes repair while inspector rejects the acceptance test. Expected: Keep completion evidence, block qualified release and retain defect/rework. MA80-07 (NotRun): Switch a component after quality inspection but before releasing equipment. Expected: Reject stale evidence bound to prior configuration and require applicable reinspection. MA80-14 (NotRun): Try to release while approval exists but reliable inspection or permit closure is unavailable. Expected: Keep pending and do not transition; display prerequisites without giving machinery-control instructions. Confirm the owning boundary’s local invariant, unchanged unrelated state and source-linked readback.
