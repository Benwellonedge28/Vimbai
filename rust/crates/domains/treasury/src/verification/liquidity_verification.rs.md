<!-- Verify restrictions and forecast coverage separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified status by bucket.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

A pooled total is not a qualified availability view.

# Integration

~~~text
Native account availability and restriction evidence
   ↓
Verify restrictions and forecast coverage separately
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

**Proposed; NotRun.** **NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available.
