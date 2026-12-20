<!-- Authoritative read adapter boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns authoritative read adapter boundary for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Typed Unavailable is distinct from an authorized, independently verified empty source result.

# Integration

~~~text
typed scoped cache lookup
   ↓
Authoritative read adapter boundary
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

Serialize versioned source scope, lookup ref, typed outcome without raw protected data.

# Testing

**Proposed; NotRun.** Cache disabled; source success gives same value or explicit unavailable, not fabricated empty.
