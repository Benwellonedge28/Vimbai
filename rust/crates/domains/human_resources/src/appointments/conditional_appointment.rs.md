<!-- Pending effective appointment; planned design only, no implementation claimed. -->

# Ownership

This file owns represent future or unmet appointment conditions.

# Does not own

This file does not own issuing account, work schedule or pay.

# Invariants

Offer acceptance before start stays conditional for active-job purpose.

# Integration

~~~text
Admitted acceptance and condition evidence
   ↓
Pending effective appointment
   ↓
Appointment status read
~~~

# Scalability

Index pending conditions by approved Book.

# Determinism

Use qualified effective instant and revision.

# Resource safety

No automatic grant from passed clock alone.

# Errors

ConditionsUnmet, StartUnverified.

# Serialization

Serialize condition refs and current qualification independently.

# Testing

**Proposed; NotRun.** Accept before planned date; no downstream job claim.
