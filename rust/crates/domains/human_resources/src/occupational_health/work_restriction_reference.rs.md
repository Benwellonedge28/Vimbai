<!-- Minimal roster restriction reference; planned design only, no implementation claimed. -->

# Ownership

This file owns share authorized functional constraint and expiry.

# Does not own

This file does not own clinical interpretation or sensitive narrative export.

# Invariants

Roster receives restriction and expiry only; lapsed proof needs owner reassessment.

# Integration

~~~text
Qualified privacy-filtered owner payload
   ↓
Minimal roster restriction reference
   ↓
Roster decision input
~~~

# Scalability

Index only permitted fields and expiry.

# Determinism

Freeze effective term and approved scope.

# Resource safety

No diagnosis/incident narrative retained in roster projection.

# Errors

RestrictionExpired and ScopeMismatch.

# Serialization

Serialize minimal restriction, expiry and qualifying reference.

# Testing

**Proposed; NotRun.** Inspect permission-scoped roster for missing clinical fields.
