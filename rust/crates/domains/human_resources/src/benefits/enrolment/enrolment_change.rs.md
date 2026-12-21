<!-- Distinct future effective benefit change; planned design only, no implementation claimed. -->

# Ownership

This file owns stage revised effective eligibility and keep prior history.

# Does not own

This file does not own automatically changing insurer coverage.

# Invariants

Later disjoint window may qualify; overlapping changes require explicit predecessor/release review.

# Integration

~~~text
Original enrolment and versioned proposed change
   ↓
Distinct future effective benefit change
   ↓
Benefits approval queue
~~~

# Scalability

Page accepted and proposed intervals independently.

# Determinism

Match source plan and expected revision.

# Resource safety

No replacing prior accepted episode.

# Errors

OverlappingEnrollmentChange.

# Serialization

Keep current and proposed intervals distinct.

# Testing

**Proposed; NotRun.** Proposal overlapping January refused; later disjoint remains eligible only.
