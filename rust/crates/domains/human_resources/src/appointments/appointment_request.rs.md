<!-- Appointment request staging; planned design only, no implementation claimed. -->

# Ownership

This file owns capture proposed relationship for manual review.

# Does not own

This file does not own submitting live employment or pay.

# Invariants

Future offer acceptance cannot turn underlying request into operative appointment without separate owner proof.

# Integration

~~~text
Approved request scope and application references
   ↓
Appointment request staging
   ↓
Appointment review queue
~~~

# Scalability

Index original pending requests.

# Determinism

Bind request and expected revision.

# Resource safety

Withhold private candidate data from unauthorized readers.

# Errors

AppointmentUnverified.

# Serialization

Retain provisional request and accepted scope independently.

# Testing

**Proposed; NotRun.** Before start, active appointment remains unverified.
