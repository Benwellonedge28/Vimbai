<!-- Cached derivative provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns cached derivative provenance for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Preserve the source edition and authorization context without treating them as current grant evidence.

# Integration

~~~text
qualified source loader
   ↓
Cached derivative provenance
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

Serialize versioned scoped source, data edition, evidence ref without raw protected data.

# Testing

**Proposed; NotRun.** Imported entry whose source edition retired remains quarantined.
