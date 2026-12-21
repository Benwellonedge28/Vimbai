<!-- Bind legal and customer scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Normalized owner context.

# Does not own

This file does not own Changing identity or permissions.

# Invariants

Exact Book and customer must survive aliases and imports.

# Integration

~~~text
Verified scope
   ↓
Bind legal and customer scope
   ↓
Accounting intake
~~~

# Scalability

Page contexts.

# Determinism

Pin identity mapping.

# Resource safety

Reject swapped IDs.

# Errors

ScopeMismatch.

# Serialization

Book customer version.

# Testing

**Proposed; NotRun.** Equal USD100 rows swapped fail migration.
