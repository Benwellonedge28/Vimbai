<!-- Required capability data inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns required capability data inputs for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Missing required data causes explicit unavailability; optional input must be labeled and not silently defaulted.

# Integration

~~~text
compiled capability descriptor
   ↓
Required capability data inputs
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

Serialize versioned dataset type, requiredness and compatible edition without raw protected data.

# Testing

**Proposed; NotRun.** Omit required input dataset; no eligible preview or activation is inferred.
