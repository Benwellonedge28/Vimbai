<!-- Bitemporal reference validity bounds; planned design only, no implementation claimed. -->

# Ownership

This file owns bitemporal reference validity bounds for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Check effective interval separately from knowledge time: current date alone cannot qualify a late ingested correction.

# Integration

~~~text
calendar-normalized source dates
   ↓
Bitemporal reference validity bounds
   ↓
owning platform service and qualified view
~~~

# Scalability

Apply configuration-scoped bounded work and page scope-specific reads; no business cardinality cap.

# Determinism

Pin scope, input references and policy revision; retries never broaden qualification.

# Resource safety

Use bounded Safe Rust execution; do not mutate upstream owner data or disclose unauthorized references.

# Errors

UnqualifiedScope, InvalidEvidence or BudgetExceeded retain the prior qualified view where still authorized.

# Serialization

Serialize versioned valid interval and recorded timestamp without raw protected data.

# Testing

**Proposed; NotRun.** Effective March 1 but observed April 2 remains absent for March knowledge cut.
