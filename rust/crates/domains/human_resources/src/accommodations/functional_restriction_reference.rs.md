<!-- Minimum functional disclosure to roster; planned design only, no implementation claimed. -->

# Ownership

This file owns project only authorized operational restriction.

# Does not own

This file does not own medical diagnosis or employment decision.

# Invariants

Roster receives limited function and expiry without diagnosis; expired evidence goes back to qualified owner.

# Integration

~~~text
Qualified restriction owner proof and scoped viewer purpose
   ↓
Minimum functional disclosure to roster
   ↓
Roster input projection
~~~

# Scalability

Page approved fields only.

# Determinism

Pin scoped restriction validity edition.

# Resource safety

Do not retain private incident narrative in roster output.

# Errors

RestrictionExpired, UnauthorizedPurpose.

# Serialization

Serialize short approved description and expiry; not medical data.

# Testing

**Proposed; NotRun.** Authorized scheduling view excludes diagnosis even with original evidence.
