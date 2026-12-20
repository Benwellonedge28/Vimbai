<!-- Capability descriptor owner reference; planned design only, no implementation claimed. -->

# Ownership

This file owns capability descriptor owner reference for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Unresolved ownership cannot select an executable provider. Owner is distinct from advertised provider.

# Integration

~~~text
declaring service registry
   ↓
Capability descriptor owner reference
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

Serialize versioned descriptor, owner identity and provenance ref without raw protected data.

# Testing

**Proposed; NotRun.** Missing owner reference blocks qualification even when a provider name is present.
