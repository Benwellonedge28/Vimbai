<!-- Separate interruption outcome for actual exit; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve original exit receipt before any later evidence.

# Does not own

This file does not own automatically retrying exit or account actions.

# Invariants

Notice acknowledged future remains no actual separation; uncertain actual exit demands exact owner readback.

# Integration

~~~text
Original separation operation, notice and receipt
   ↓
Separate interruption outcome for actual exit
   ↓
Offboarding recovery
~~~

# Scalability

Query original stable operation by scoped identity.

# Determinism

Check actual effective time and original digest.

# Resource safety

No replay to access or payroll from interruption.

# Errors

ExitOutcomeUnknown.

# Serialization

Keep original exit and downstream receipts independently.

# Testing

**Proposed; NotRun.** Lost exit reply resolves original scope only.
