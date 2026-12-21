<!-- Authorized provenance summary; planned design only, no implementation claimed. -->

# Ownership

This file owns authorized provenance summary for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

A recipient may see allowed provenance status without raw private source metadata.

# Integration

~~~text
source owner evidence and current visibility
   ↓
Authorized provenance summary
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

Serialize versioned artifact edition, allowed source ref and audience scope without raw protected data.

# Testing

**Proposed; NotRun.** After revocation public output shows allowed redacted status only.
