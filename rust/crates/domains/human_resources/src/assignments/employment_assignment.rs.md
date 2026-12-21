<!-- Scoped assignment binding; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve exact employment subject and owned role identity.

# Does not own

This file does not own creating accounts or paying worker.

# Invariants

Two identically named workers retain separate roles by Book scope.

# Integration

~~~text
Worker and employment refs
   ↓
Scoped assignment binding
   ↓
Workforce assignment view
~~~

# Scalability

Page assignments in one Book.

# Determinism

Freeze stable employment and role IDs.

# Resource safety

Never discover other-Book details on lookup.

# Errors

SubjectMismatch.

# Serialization

Record scoped subject and assignment revision.

# Testing

**Proposed; NotRun.** Same name in different Books stays separate.
