<!-- Namespace capacity counters; planned design only, no implementation claimed. -->

# Ownership

This file owns namespace capacity counters for its scoped interface.

# Does not own

This file does not own authoritative record mutation, current grant issuance or financial effects.

# Invariants

Keep committed and reserved usage separate; tenant and shared resource ceilings are independent.

# Integration

~~~text
namespace budget port
   ↓
Namespace capacity counters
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

Serialize versioned namespace, committed, reserved, budget policy without raw protected data.

# Testing

**Proposed; NotRun.** One claimant throttles at its configured 600-item fixture capacity; another eligible claimant can load.
