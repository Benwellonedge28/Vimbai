<!-- Separate concurrent assignment proofs; planned design only, no implementation claimed. -->

# Ownership

This file owns track secondary role evidence independently of primary hours.

# Does not own

This file does not own assigning aggregate hours across A1/A2.

# Invariants

W1/A1 approval cannot qualify W1/A2's equal recorded hours.

# Integration

~~~text
Scoped assignment and its owner reference
   ↓
Separate concurrent assignment proofs
   ↓
Time reconciliation
~~~

# Scalability

Lookup exact assignment ID not actor alone.

# Determinism

Pin each approved scope revision and hour basis separately.

# Resource safety

Do not fallback to primary role evidence.

# Errors

AssignmentMismatch.

# Serialization

Keep primary/secondary proof references independent.

# Testing

**Proposed; NotRun.** Equal totals within different roles fail cross-use.
