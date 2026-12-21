<!-- Administrative coverage projection; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative coverage projection for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Use unresolved/ambiguous classifications rather than invented associations when identities cannot be qualified.

# Integration

~~~text
qualified scope-specific dataset cuts
   ↓
Administrative coverage projection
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

Serialize versioned scope, cutoff and verified row references without raw protected data.

# Testing

**Proposed; NotRun.** Ambiguous jurisdiction remains explicit in authorized coverage view.
