<!-- Cache entry revision; planned design only, no implementation claimed. -->

# Ownership

This file owns cache entry revision for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Maintain revision independently of expiration; a live but superseded revision cannot replace the current one.

# Integration

~~~text
atomic backend compare result
   ↓
Cache entry revision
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

Serialize versioned entry ID, observed revision, expected revision without raw protected data.

# Testing

**Proposed; NotRun.** A still-fresh revision 3 refill loses the comparison against stored revision 4.
