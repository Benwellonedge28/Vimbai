<!-- Represent reopened review separately; planned design only, no implementation claimed. -->

# Ownership

This file owns New review decision referencing original.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

No silent overwrite, posting or retroactive identity mapping.

# Integration

~~~text
Closed evidence packet and approved reopening reason
   ↓
Represent reopened review separately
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
