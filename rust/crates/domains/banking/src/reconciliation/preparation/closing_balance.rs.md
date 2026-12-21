<!-- Classify observed closing separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Observed balance with availability unknown.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

USD100 observed is not verified spendable balance even with known restriction.

# Integration

~~~text
Statement snapshot and final closing observation
   ↓
Classify observed closing separately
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
