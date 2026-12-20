<!-- Mandate version retention; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve prior decision and draft revision links.

# Does not own

This file does not own authorizing changed mandate automatically.

# Invariants

Changing proposal after approval needs new authorization before successor routing.

# Integration

~~~text
Earlier mandate and exact proposed successor
   ↓
Mandate version retention
   ↓
Mandate review
~~~

# Scalability

Page immutable mandate edition history.

# Determinism

Bind approval to semantic digest.

# Resource safety

No latest alias fallback on approval.

# Errors

RevisionMismatch.

# Serialization

Keep approved prior and pending changed revision.

# Testing

**Proposed; NotRun.** Modify merged mandate after approval; no activation.
