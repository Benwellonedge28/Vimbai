<!-- Effective term validation; planned design only, no implementation claimed. -->

# Ownership

This file owns verify usage date against active accepted terms.

# Does not own

This file does not own assigning work based on draft offer.

# Invariants

Pending offer cannot qualify worked time in later date range.

# Integration

~~~text
Old valid term and offered successor refs
   ↓
Effective term validation
   ↓
Work-time eligibility
~~~

# Scalability

Lookup exact covered employment date.

# Determinism

Use authorized half-open term boundaries.

# Resource safety

Reject if later day lacks accepted successor proof.

# Errors

TermCoverageUnknown.

# Serialization

Store expected effective interval and verification result.

# Testing

**Proposed; NotRun.** Time after expiry remains unqualified.
