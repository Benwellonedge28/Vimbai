<!-- Private person-reference read model; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve allowed identity reference for HR use.

# Does not own

This file does not own creating account or assigning access.

# Invariants

Qualified appointment without separate Identity evidence cannot show account creation or grants.

# Integration

~~~text
Scoped Identity reference and HR appointment proof
   ↓
Private person-reference read model
   ↓
Appointment projection
~~~

# Scalability

Page authorized references only.

# Determinism

Pin original subject identity and revision.

# Resource safety

Filter before counts; no unapproved linkage.

# Errors

UnverifiedPersonRef, ScopeMismatch.

# Serialization

Keep qualified reference opaque to default readers.

# Testing

**Proposed; NotRun.** Appointment remains visible to authorized HR without inferred account.
