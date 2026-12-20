<!-- Differentiate retry and duplicate transaction concern; planned design only, no implementation claimed. -->

# Ownership

This file owns Separate case or identical-delivery result.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

Two USD20 equal-looking rows with different IDs are not duplicates by value alone.

# Integration

~~~text
Observed source row IDs and original digests
   ↓
Differentiate retry and duplicate transaction concern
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

**Proposed; NotRun.** **NotRun.** Import two identical-looking USD 20 entries with different qualified provider IDs, then retry identical feed bytes. Keep both entries, never import either twice, and flag missing statement continuation.
