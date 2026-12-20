<!-- Operative appointment proof; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify future acceptance separately from operative confirmation.

# Does not own

This file does not own activating accounts or creating wages.

# Invariants

Accepted offer before start can advance application but does not automatically confirm active job.

# Integration

~~~text
Offer acceptance and independently qualified appointment evidence
   ↓
Operative appointment proof
   ↓
Appointment lifecycle read
~~~

# Scalability

Page pending and operative cases separately.

# Determinism

Bind exact subject and effective date.

# Resource safety

Do not leak private evidence refs.

# Errors

NotYetEffective, ConfirmationUnknown.

# Serialization

Store provisional acceptance separate from qualified operative status.

# Testing

**Proposed; NotRun.** Before start no active job, payroll, or Book access.
