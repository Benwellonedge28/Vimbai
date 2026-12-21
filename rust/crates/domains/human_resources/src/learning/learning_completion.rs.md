<!-- Course completion not independent qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns record completed curriculum without assuming a role credential.

# Does not own

This file does not own issuing certification or work assignment.

# Invariants

Completed internal course does not qualify separately verified current credential.

# Integration

~~~text
Course outcome and independent credential requirement
   ↓
Course completion not independent qualification
   ↓
Qualification review
~~~

# Scalability

Page course evidence scoped to intended worker.

# Determinism

Pin curriculum edition and completion cut.

# Resource safety

Do not conflate training and authority credential.

# Errors

CredentialUnverified.

# Serialization

Retain distinct source IDs and applicability status.

# Testing

**Proposed; NotRun.** Course complete but required credential absent yields no role qualification.
