<!-- Recover HR handoff without repeat submission; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve original payroll handoff receipt for exact late delta.

# Does not own

This file does not own calculating or issuing additional pay.

# Invariants

Original USD240 unchanged; late USD20 request not presumed submitted/applied after transport timeout.

# Integration

~~~text
Original adjustment submission and Payroll owner readback
   ↓
Recover HR handoff without repeat submission
   ↓
HR payroll coordination recovery
~~~

# Scalability

Index scoped original IDs.

# Determinism

Verify exact delta duration/rate proof and period.

# Resource safety

Unknown doesn't authorize fresh original ID.

# Errors

SubmissionOutcomeUnknown.

# Serialization

Keep original closed run and late receipt separately.

# Testing

**Proposed; NotRun.** Interrupt after owner submit then query same result once.
