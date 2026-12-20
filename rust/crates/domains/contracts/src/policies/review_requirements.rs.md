<!-- Revision-bound disputed term review; planned design only, no implementation claimed. -->

# Ownership

This file owns qualification of review against one term edition.

# Does not own

This file does not own whole-contract assent from partial review.

# Invariants

Record accepted term only. Stale review cannot certify changed draft or remaining disputed terms

# Integration

~~~text
Reviewer receipt and typed term revision
   ↓
Revision-bound disputed term review
   ↓
Draft review gate
~~~

# Scalability

page term evidence under one revision

# Determinism

pin accepted term and governing review edition

# Resource safety

reject mismatched term digest before status change

# Errors

ReviewStale, TermOutOfScope

# Serialization

term effect and edition refs independently from contract state

# Testing

**Proposed; NotRun.** Assent to one of two disputed terms leaves other unaccepted; stale review cannot qualify successor.
