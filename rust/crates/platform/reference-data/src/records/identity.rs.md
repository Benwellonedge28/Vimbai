<!-- Reference record stable identity; planned design only, no implementation claimed. -->

# Ownership

This file owns reference record stable identity for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Display labels are not durable identity; distinguish identical names under different controlled vocabularies.

# Integration

~~~text
source native identifier and scoped dataset
   ↓
Reference record stable identity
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

Serialize versioned source namespace, native code and stable record ref without raw protected data.

# Testing

**Proposed; NotRun.** Equal names mapped to different stable IDs remain distinct.
