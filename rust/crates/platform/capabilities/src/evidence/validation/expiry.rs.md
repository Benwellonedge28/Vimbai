<!-- Evidence expiry without cache extension; planned design only, no implementation claimed. -->

# Ownership

This file owns evidence expiry without cache extension for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Expiry is exclusive at specified boundary; caching does not renew underlying eligibility.

# Integration

~~~text
verified owner evidence and check time
   ↓
Evidence expiry without cache extension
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

Serialize versioned start, expiry, observed cutoff and owner ref without raw protected data.

# Testing

**Proposed; NotRun.** At expiry instant, cached evidence is ineligible without refreshed owner proof.
