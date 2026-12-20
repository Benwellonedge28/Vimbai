<!-- Admission receipt is not application; planned design only, no implementation claimed. -->

# Ownership

This file owns evidencing one accepted scoped task admission.

# Does not own

This file does not own proving owner application or posting.

# Invariants

Internal admission supports queued status only; owner evidence remains independent.

# Integration

~~~text
Qualified queue record
   ↓
Admission receipt is not application
   ↓
Task progress reader
~~~

# Scalability

Page admissions by occurrence.

# Determinism

Pin scope, occurrence and revision.

# Resource safety

Status reads never initiate retry.

# Errors

AdmissionUnknown differs from EffectUnverified.

# Serialization

Record separate admission and owner effect identifiers.

# Testing

**Proposed; NotRun.** Queued and attempted without owner receipt never displays Applied.
