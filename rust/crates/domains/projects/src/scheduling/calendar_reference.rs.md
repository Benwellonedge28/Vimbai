<!-- Exact working calendar reference; planned design only, no implementation claimed. -->

# Ownership

This file owns bind time calculations to authorized calendar revision.

# Does not own

This file does not own defining HR hours or changing deadlines.

# Invariants

The uninterrupted-calendar fixture yields5; calendar unknown cannot be assumed uninterrupted.

# Integration

~~~text
Qualified calendar owner reference
   ↓
Exact working calendar reference
   ↓
Scheduling calculations
~~~

# Scalability

Cache immutable calendar editions by scope.

# Determinism

Pin calendar and timezone revision.

# Resource safety

Do not fabricate working intervals.

# Errors

CalendarUnavailable.

# Serialization

Retain original owner calendar proof ID.

# Testing

**Proposed; NotRun.** Omit qualified calendar and mark finish unknown.
