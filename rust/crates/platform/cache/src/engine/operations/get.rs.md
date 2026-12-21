<!-- Scoped cache lookup behavior; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped cache lookup behavior for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Recheck current scope before observing existence, title or freshness regardless of TTL.

# Integration

~~~text
authorized key request
   ↓
Scoped cache lookup behavior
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

Serialize versioned typed scope key, expected generation and permitted state without raw protected data.

# Testing

**Proposed; NotRun.** Revoked Book reader cannot see a title or distinguish a hit from absence.
