<!-- Compare two reconcilable historical cuts; planned design only, no implementation claimed. -->

# Ownership

This file owns Actual identity-level differences.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

Equal totals with different source identity fail; historical legacy view preserved.

# Integration

~~~text
Original and later account-scoped snapshots
   ↓
Compare two reconcilable historical cuts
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

**Proposed; NotRun.** **NotRun.** Two historical feeds total the same amount but map to different accounts. Cutover blocks on original identity mismatch, while legacy reads stay unchanged.
