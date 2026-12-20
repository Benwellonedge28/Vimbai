<!-- Distinguish exit eligibility from financial outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns carry existing exit confirmation for approved next review.

# Does not own

This file does not own initiating final paycheck or proving settlement.

# Invariants

Acknowledged future notice is no operative separation; active exit proof separate from access and settlement.

# Integration

~~~text
Original notice and independent effective exit receipt
   ↓
Distinguish exit eligibility from financial outcome
   ↓
Payroll review input
~~~

# Scalability

Page scoped separation evidence.

# Determinism

Pin original worker and period/version.

# Resource safety

Don't create pay result from HR acknowledgment.

# Errors

SeparationUnverified.

# Serialization

Store exact exit evidence and no inferred pay field.

# Testing

**Proposed; NotRun.** Future acknowledgment never qualifies final payroll input.
