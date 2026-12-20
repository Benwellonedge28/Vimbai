<!-- Destination Appropriation Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns destination appropriation reference for Public Finance. The pinned owner design declares `src/virements/destination_appropriation_reference.rs` at line 1181.

# Does not own

This file does not own general budget balance mutation, custody, statutory decision-making, financial recognition or ledger posting.

# Invariants

Planned module; absent at the pin. PUBLIC-FINANCE-DESIGN.md line 1181 specifies src/virements/destination_appropriation_reference.rs. Required behavior: Pin eligible destination scope and authorisation; same currency and fiscal policy are explicit prerequisites.

# Integration

~~~text
qualified fiscal authority or scoped fiscal evidence
   ↓
Destination Appropriation Reference evidence boundary
   ↓
authorised budget, Treasury or fiscal reporting consumer
~~~

# Scalability

No semantic limit is imposed on qualified fiscal periods, budget lines or commitments. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, fiscal cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, currency, fiscal period, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

**Proposed; NotRun.** Transfer USD15 within authorised envelope while another worker commits against the original source revision. Expected: Both sides move atomically under valid authority, or neither changes; totals and original approved version remain intact. At the destination appropriation reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Required behavior: Pin eligible destination scope and authorisation; same currency and fiscal policy are explicit prerequisites. Compare source result, not an inferred write.
