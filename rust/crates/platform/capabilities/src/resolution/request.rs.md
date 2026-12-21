<!-- Scoped capability request identity; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped capability request identity for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Request assertions do not establish scoped permission; actor claims need current owner decisions.

# Integration

~~~text
authenticated actor context and typed request
   ↓
Scoped capability request identity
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

Serialize versioned scope, actor, operation and mode without raw protected data.

# Testing

**Proposed; NotRun.** A ready provider and active subscription do not qualify a revoked Book role.
