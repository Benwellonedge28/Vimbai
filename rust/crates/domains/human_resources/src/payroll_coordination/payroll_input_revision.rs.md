<!-- Original payroll input edition; planned design only, no implementation claimed. -->

# Ownership

This file owns carry qualified HR input revision plus isolated correction deltas.

# Does not own

This file does not own reopening or editing an accepted run.

# Invariants

7 approved hours at cutoff stays original; separately approved +1 hour is a new adjustment request.

# Integration

~~~text
Approved initial time and later correction refs
   ↓
Original payroll input edition
   ↓
Payroll input history
~~~

# Scalability

Page frozen original and adjustment inputs separately.

# Determinism

Use stable effective and knowledge cut.

# Resource safety

No historical snapshot overwrite.

# Errors

CorrectionUnverified and CutMismatch.

# Serialization

Carry initial revision and separate signed delta.

# Testing

**Proposed; NotRun.** Later +1 does not modify cutoff input seven.
