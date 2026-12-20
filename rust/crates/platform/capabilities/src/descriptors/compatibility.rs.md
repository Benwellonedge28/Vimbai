<!-- Legacy descriptor migration aliases; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy descriptor migration aliases for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Ambiguity cannot change profile identity; retain unknown legacy strings as unresolved.

# Integration

~~~text
versioned alias authority
   ↓
Legacy descriptor migration aliases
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

Serialize versioned legacy alias, matching profile identity and scope if verified without raw protected data.

# Testing

**Proposed; NotRun.** Legacy Business does not silently map to Hustle or Sole Trader.
