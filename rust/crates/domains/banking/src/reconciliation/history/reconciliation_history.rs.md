<!-- List original reconciliation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Immutable history and case references.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

Do not replace old account links using current display names.

# Integration

~~~text
Book and account with cursor snapshot
   ↓
List original reconciliation evidence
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
