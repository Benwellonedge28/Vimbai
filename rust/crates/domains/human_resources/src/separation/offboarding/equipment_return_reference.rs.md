<!-- Equipment Return Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns equipment return reference for human_resources. The pinned owner design declares `src/separation/offboarding/equipment_return_reference.rs` at line 2332.

# Does not own

This file does not own autonomous hiring decisions, access grants, payroll execution or posting.

# Invariants

Planned module, absent at the pin. HUMAN-RESOURCES-DESIGN.md line 2332 specifies src/separation/offboarding/equipment_return_reference.rs. Required behavior: Verify owner receipt and exact equipment identity, not requested return.

# Integration

~~~text
authorized candidate, employer or assignment evidence
   ↓
Equipment Return Reference evidence boundary
   ↓
authorized HR or independent employment consumer
~~~

# Scalability

No semantic limit is imposed on qualified records, native amounts or revisions. Use configurable budgets and stable cursors.

# Determinism

Freeze exact party, scope, source cut, currency and revisions. Equivalent replay cannot change monetary allocation.

# Resource safety

Use Safe Rust. Bound resource use, resume verified checkpoints and release transient state on cancellation.

# Errors

Distinguish invalid, unauthorized, partial, incomplete, conflicting and unknown outcomes. Never report unverified effects.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Record exit effective date while revocation and final payroll are still awaiting owner receipts. Expected: Keep separation, access removal and settlement distinct and block unauthorized future admission. At the equipment return reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Required behavior: Verify owner receipt and exact equipment identity, not requested return. Compare source result, not an inferred write.
