<!-- Exact dataset version prerequisites; planned design only, no implementation claimed. -->

# Ownership

This file owns exact dataset version prerequisites for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Bind required dataset dependencies by owner/version rather than plausible label or matching counts.

# Integration

~~~text
published edition metadata
   ↓
Exact dataset version prerequisites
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

Serialize versioned scoped dependency refs, required editions without raw protected data.

# Testing

**Proposed; NotRun.** Same count against wrong owner cannot qualify activation.
