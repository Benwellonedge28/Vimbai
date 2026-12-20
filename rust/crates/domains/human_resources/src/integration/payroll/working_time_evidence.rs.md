<!-- Lossless time proof transport; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact approved time payload for Payroll consumer.

# Does not own

This file does not own editing original payroll calculation.

# Invariants

Eight scheduled, seven approved emits seven at cutoff and later one as separate correction evidence.

# Integration

~~~text
HR approved-time receipt and period
   ↓
Lossless time proof transport
   ↓
Payroll import boundary
~~~

# Scalability

Page qualified intervals per assignment.

# Determinism

Use stable origin IDs and exact duration units.

# Resource safety

Incomplete approved inputs not zero.

# Errors

TimeProofUnverified, UnitMismatch.

# Serialization

Serialize scheduled refs and approved duration distinctly.

# Testing

**Proposed; NotRun.** Check input seven and preserve late +1 as separate delta.
