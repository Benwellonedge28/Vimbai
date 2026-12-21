<!-- Qualify projection extent; planned design only, no implementation claimed. -->

# Ownership

This file owns Watermark plus incomplete state.

# Does not own

This file does not own Payment execution, title mutation, Book grants or financial posting.

# Invariants

Equal counts with wrong stable issuer fail qualification.

# Integration

~~~text
Stable issuer/class and covered edition range
   ↓
Qualify projection extent
   ↓
Authorized scope and register review
~~~

# Scalability

Page scoped holders, classes or facts at a common source cut.

# Determinism

Pin quantity basis, scope and effective/evidence edition.

# Resource safety

No implicit effects or disclosure from admission of a projection.

# Errors

ScopeDenied, EvidenceIncomplete.

# Serialization

Retain exact source refs and admissible status separately.

# Testing

**Proposed; NotRun.** **Migration mismatch and measured scalability (NotRun).** Import same counts and quantities with one legacy class mapped to wrong stable issuer; block activation. Preserve legacy responses and immutable historical source. For projected scale, record seed, dataset and configuration, compare correctness against small reference and vary breadth/depth plus restriction mix before interpreting benchmarks.
