<!-- Explicit capability support modes; planned design only, no implementation claimed. -->

# Ownership

This file owns explicit capability support modes for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

A compatibility display fallback never becomes runtime support.

# Integration

~~~text
qualified provider manifest
   ↓
Explicit capability support modes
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

Serialize versioned versioned mode list, provider edition and evidence without raw protected data.

# Testing

**Proposed; NotRun.** Unknown provider health with full legacy layout still has no qualified runtime support.
