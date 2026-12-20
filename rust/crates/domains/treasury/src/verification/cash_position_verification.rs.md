<!-- Qualify source-complete cash position; planned design only, no implementation claimed. -->

# Ownership

This file owns Complete or explicitly missing account rows.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

One unverified bank observation keeps whole demanded cut partial.

# Integration

~~~text
Expected accounts and latest entitled observations
   ↓
Qualify source-complete cash position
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

**Proposed; NotRun.** **NotRun.** A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity.
