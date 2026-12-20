<!-- Publish observation and projection separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Authorized report content only.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

Expected inflow remains modelled, not available.

# Integration

~~~text
Approved scenario and scoped actual baseline
   ↓
Publish observation and projection separately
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

**Proposed; NotRun.** A USD 20 expected inflow does not increase qualified current cash. A model may forecast the additional USD 20 while maintaining observation and confidence evidence separately.
