<!-- Effective appointment proof; planned design only, no implementation claimed. -->

# Ownership

This file owns validate current manager authority for exact Book and time.

# Does not own

This file does not own issuing appointments or adding grants.

# Invariants

Appointment expired at 12:00 cannot authorize 12:01 despite historical approval or current other-Book grant.

# Integration

~~~text
Appointment owner receipt and current authorization
   ↓
Effective appointment proof
   ↓
Departmental command gate
~~~

# Scalability

Index active scope and effective bounds.

# Determinism

Use authoritative action-time cut.

# Resource safety

No other-Book identifiers in denial.

# Errors

AppointmentExpired and ScopeMismatch.

# Serialization

Internal references only with typed scoped decision.

# Testing

**Proposed; NotRun.** 12:01 action denied; no cross-Book disclosure.
