<!-- Build candidates without consuming rows; planned design only, no implementation claimed. -->

# Ownership

This file owns Rankable evidence.

# Does not own

This file does not own Confirming match.

# Invariants

Preserve independently distinct USD30 rows despite same reference.

# Integration

~~~text
Statement rows
   ↓
Build candidates without consuming rows
   ↓
Review queue
~~~

# Scalability

Page stable identities.

# Determinism

Pin source digests.

# Resource safety

No candidate writes.

# Errors

AmbiguousEvidence.

# Serialization

Row refs and candidate reason.

# Testing

**Proposed; NotRun.** Equal USD30 refs both visible.
