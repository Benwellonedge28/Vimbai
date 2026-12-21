<!-- Declared capability descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns declared capability descriptor for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

A descriptor states declared function identity and inputs, not observed executable provider readiness.

# Integration

~~~text
pinned approved catalogue
   ↓
Declared capability descriptor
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

Serialize versioned capability, declared metadata revision, scope without raw protected data.

# Testing

**Proposed; NotRun.** A descriptor without any eligible provider remains unavailable.
