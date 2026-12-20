<!-- Capability readiness classification; planned design only, no implementation claimed. -->

# Ownership

This file owns capability readiness classification for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Unknown current readiness is not declared unsupported, available or permission to execute.

# Integration

~~~text
required separate decision inputs
   ↓
Capability readiness classification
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

Serialize versioned typed readiness, scope and evidence refs without raw protected data.

# Testing

**Proposed; NotRun.** Legacy presentation can use fallback without returning Ready.
