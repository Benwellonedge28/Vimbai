<!-- Control reviewer visibility and completeness; planned design only, no implementation claimed. -->

# Ownership

This file owns Authorized review view, unknown when missing.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

Revocation hides stale metadata.

# Integration

~~~text
Current approval scope and unevaluated fields
   ↓
Control reviewer visibility and completeness
   ↓
Authorized advisory and evidence review consumers
~~~

# Scalability

Bound scope and time windows; page original facts with fixed cursor coverage.

# Determinism

Pin source revision, native denomination and the effective cut.

# Resource safety

Do not elevate partial or stale observations into qualified actions.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact source refs, separate proof state and version.

# Testing

**Proposed; NotRun.** An unevaluated performance series is not displayed as 0%; revoking access removes even stale titles from a qualified view.
