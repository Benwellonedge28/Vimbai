<!-- Namespace generation; planned design only, no implementation claimed. -->

# Ownership

This file owns namespace generation for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Reject a refill that captured a generation older than the current scoped generation.

# Integration

~~~text
registry invalidation checkpoint
   ↓
Namespace generation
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

Serialize versioned scope, generation, captured checkpoint without raw protected data.

# Testing

**Proposed; NotRun.** A refill from generation 7 cannot publish after generation increments to 8.
