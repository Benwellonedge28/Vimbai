<!-- Preserve real unresolved balance difference; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact residual and open reason.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

Do not treat residual as spendable, fee, or correction by assumption.

# Integration

~~~text
Observed and expected compatible amount/ref data
   ↓
Preserve real unresolved balance difference
   ↓
Authorized scoped review projection
~~~

# Scalability

Page only the covered source population.

# Determinism

Pin original source revisions, effective cut and native units.

# Resource safety

No mutation from an incomplete observation or advisory projection.

# Errors

ScopeMismatch, EvidenceIncomplete.

# Serialization

Carry stable underlying references, effective cut and typed outcome.

# Testing

**Proposed; NotRun.** **NotRun.** An account carries placeholder USD 0, observed USD 100 and a USD 20 restriction. Report each separately; do not assert spendable USD 80 without qualified bank availability and the defined basis.
