<!-- Reference edition continuity; planned design only, no implementation claimed. -->

# Ownership

This file owns reference edition continuity for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Identical row counts do not prove semantic continuity when alias ownership or edition changed.

# Integration

~~~text
validated migration crosswalk
   ↓
Reference edition continuity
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

Serialize versioned mapping edition, prior and new identities without raw protected data.

# Testing

**Proposed; NotRun.** Wrong owner on one alias blocks cutover despite equal counts.
