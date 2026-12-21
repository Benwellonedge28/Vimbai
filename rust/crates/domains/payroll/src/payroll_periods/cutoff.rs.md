<!-- Immutable payroll cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns determine period boundary for eligible input admission.

# Does not own

This file does not own reopening finalized payroll or transferring funds.

# Invariants

A correction from 24 to 26 hours known after close stays outside original run; date eligibility does not approve a new run.

# Integration

~~~text
Frozen payroll cutoff and approved time correction occurrence
   ↓
Immutable payroll cutoff
   ↓
Run input validation
~~~

# Scalability

Index approved time by Book and effective period.

# Determinism

Pin authoritative known-at and effective timestamps separately.

# Resource safety

Never admit late changes through latest-value fallback.

# Errors

CutHistorical and EligibilityUnknown.

# Serialization

Store registered cutoff edition and typed disposition.

# Testing

**Proposed; NotRun.** After-close +2 remains external to original USD240 run.
