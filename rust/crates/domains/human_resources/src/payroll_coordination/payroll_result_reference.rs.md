<!-- Independent payroll result proof; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify authorized original payroll run receipt reference.

# Does not own

This file does not own creating a run or initiating transfers.

# Invariants

Appointment alone doesn't qualify pay outcome; require exact independent owner proof.

# Integration

~~~text
Original employee and approved run identity with optional durable result
   ↓
Independent payroll result proof
   ↓
HR payroll status view
~~~

# Scalability

Lookup original result by scope.

# Determinism

Verify worker, period and revision.

# Resource safety

Don't expose wage detail to unrelated readers.

# Errors

PayrollOutcomeUnverified, ScopeMismatch.

# Serialization

Keep qualified result reference separate from any accounting proof.

# Testing

**Proposed; NotRun.** Synthetic appointment gives no Payrun/posted flag.
