<!-- Reference dataset coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns reference dataset coverage for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Do not substitute an equal display label for an uncovered jurisdiction or identity range.

# Integration

~~~text
approved scoped descriptor
   ↓
Reference dataset coverage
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

Serialize versioned scope predicate, coverage bounds, version without raw protected data.

# Testing

**Proposed; NotRun.** Uncovered jurisdiction stays explicitly unavailable rather than resolving same-name alternatives.
