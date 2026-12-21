<!-- Declared same-rank conflict; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify unresolved competing actions for manual review.

# Does not own

This file does not own creating an automatic winner.

# Invariants

Equal approved eligibility and no tie rule means conflict, not first-arrival selection.

# Integration

~~~text
Candidate set and versioned precedence policy
   ↓
Declared same-rank conflict
   ↓
Rule review
~~~

# Scalability

Sort scoped candidates for comparison only.

# Determinism

Stable ordering independent of observations.

# Resource safety

No auto enqueue on unresolved tie.

# Errors

ConflictUnresolved.

# Serialization

Persist candidate identities and absent policy reason.

# Testing

**Proposed; NotRun.** Permuted inputs same conflict and zero proposed effects.
