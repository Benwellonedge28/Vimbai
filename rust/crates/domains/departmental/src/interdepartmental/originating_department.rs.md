<!-- Origin scoped identity; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact issuing department and Book for internal operation.

# Does not own

This file does not own moving funds or granting membership.

# Invariants

Correct numbers from another Book do not qualify accepted service or draft charge.

# Integration

~~~text
Original issuing department and current scope proof
   ↓
Origin scoped identity
   ↓
Operation precheck
~~~

# Scalability

Lookup stable origin before evaluating amounts.

# Determinism

Pin Book scope and relevant authority edition.

# Resource safety

Don't disclose unauthorized alternative origin.

# Errors

OriginScopeMismatch.

# Serialization

Keep opaque qualified origin ref and status.

# Testing

**Proposed; NotRun.** Cross-Book 6 and USD15 not qualifying.
