<!-- Saved capability resolution scope; planned design only, no implementation claimed. -->

# Ownership

This file owns saved capability resolution scope for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Snapshot binds each decision to its exact profile/authority version; current decision check is independent from historical capture.

# Integration

~~~text
qualified resolution decisions
   ↓
Saved capability resolution scope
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

Serialize versioned profile, scoped decision and provider revisions without raw protected data.

# Testing

**Proposed; NotRun.** After changing profile, saved snapshot cannot confer prior access to new scope.
