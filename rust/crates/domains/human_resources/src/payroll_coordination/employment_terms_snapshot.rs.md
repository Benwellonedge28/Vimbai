<!-- Pinned terms for closed HR handoff; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze qualified terms relevant to original payroll period.

# Does not own

This file does not own reopening run or rewriting history.

# Invariants

Late correction does not retarget original terms or change USD240 result.

# Integration

~~~text
Approved employment terms and related run snapshot
   ↓
Pinned terms for closed HR handoff
   ↓
Payroll historical input
~~~

# Scalability

Capture references under exact role/time scope.

# Determinism

Separate original period cut from correction cut.

# Resource safety

No live terms substitution for history.

# Errors

SnapshotUnavailable.

# Serialization

Carry original run and terms edition plus date anchor.

# Testing

**Proposed; NotRun.** After correction published historical terms unchanged.
