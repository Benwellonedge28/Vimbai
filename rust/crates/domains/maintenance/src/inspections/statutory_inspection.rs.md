<!-- Statutory Inspection evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns statutory inspection for maintenance. The pinned owner design declares `src/inspections/statutory_inspection.rs` at line 855.

# Does not own

This file does not own physical equipment control, Inventory mutation, asset valuation, money movement or posting.

# Invariants

Planned module, absent at the pin. MAINTENANCE-DESIGN.md line 855 specifies src/inspections/statutory_inspection.rs. Required behavior: Require independently qualified regulatory evidence where policy demands it; no inferred compliance.

# Integration

~~~text
authorized maintenance observations, requests or owner receipts
   ↓
Statutory Inspection evidence boundary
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

**Proposed; NotRun.** Try to release while approval exists but reliable inspection or permit closure is unavailable. Expected: Keep pending and do not transition; display prerequisites without giving machinery-control instructions. At the statutory inspection boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Required behavior: Require independently qualified regulatory evidence where policy demands it; no inferred compliance. Compare source result, not an inferred write.
