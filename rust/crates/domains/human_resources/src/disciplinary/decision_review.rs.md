<!-- Proposed disciplinary review tracking; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish independent pending review from accepted decision.

# Does not own

This file does not own automatically disciplining or changing compensation.

# Invariants

Allegation under pending independent review is not a finding or final worker effect.

# Integration

~~~text
Private allegation ref and separate decision reviewer receipt
   ↓
Proposed disciplinary review tracking
   ↓
Protected case progress
~~~

# Scalability

Page only allowed status fields.

# Determinism

Bind decision to allegation/evidence revision.

# Resource safety

Keep restricted context out of manager projection.

# Errors

ReviewPending, DecisionScopeMismatch.

# Serialization

Record evidence and qualified decision refs separately.

# Testing

**Proposed; NotRun.** Pending review produces no worker status or wage changes.
