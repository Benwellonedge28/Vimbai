<!-- Original attendance operation recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve accepted or unqualified time observation after interruption.

# Does not own

This file does not own resubmitting under different IDs.

# Invariants

Owner reply loss requires original receipt read; revoked queued submission stays provisional.

# Integration

~~~text
Stable original ID/digest and current grant
   ↓
Original attendance operation recovery
   ↓
Attendance recovery read
~~~

# Scalability

Use indexed scoped receipt resolution.

# Determinism

Pin original semantic identity and current epoch.

# Resource safety

No new effect from ambiguous read.

# Errors

OutcomeUnknown, AuthorityRevoked.

# Serialization

Retain scope and original proof state.

# Testing

**Proposed; NotRun.** Stop after commit; observe one admitted attendance result.
