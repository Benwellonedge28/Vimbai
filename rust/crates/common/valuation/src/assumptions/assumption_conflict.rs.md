<!-- Competing discount assumptions; planned design only, no implementation claimed. -->

# Ownership

This file owns recording unresolved incompatibility between eligible assumption versions.

# Does not own

This file does not own choosing a dominant curve by recency or changing financial state.

# Invariants

Conflicting supplied assumptions cannot fill a curve gap automatically. Require exact approval for any selected method.

# Integration

~~~text
Candidate assumption refs and valuation context
   ↓
Competing discount assumptions
   ↓
Valuation review
~~~

# Scalability

Group conflicts by scoped scenario/tenor.

# Determinism

Pin approved versions and report ordered candidates.

# Resource safety

Keep inputs immutable if unresolved.

# Errors

AssumptionConflict and CoverageMissing differ.

# Serialization

Store conflicting assumption IDs and authorized review state.

# Testing

**Proposed; NotRun.** Two incompatible interpolation assumptions cannot qualify an uncovered tenor.
