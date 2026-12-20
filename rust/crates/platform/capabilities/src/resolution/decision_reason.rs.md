<!-- Capability decision reason projection; planned design only, no implementation claimed. -->

# Ownership

This file owns capability decision reason projection for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Authorized recipients see only permitted reason details; denial does not reveal protected names.

# Integration

~~~text
scoped component judgments
   ↓
Capability decision reason projection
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

Serialize versioned reason category and permitted opaque input refs without raw protected data.

# Testing

**Proposed; NotRun.** Revoked role yields neutral denial with no protected IDs or titles.
