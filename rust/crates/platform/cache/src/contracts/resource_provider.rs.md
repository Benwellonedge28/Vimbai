<!-- Cache reservation port; planned design only, no implementation claimed. -->

# Ownership

This file owns cache reservation port for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Cancel and denial release only that operation's reservation exactly once.

# Integration

~~~text
scoped configured capacity authority
   ↓
Cache reservation port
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

Serialize versioned scope, reservation handle, units, disposition without raw protected data.

# Testing

**Proposed; NotRun.** Cancelled reserve frees its own units without changing other tenant accounting.
