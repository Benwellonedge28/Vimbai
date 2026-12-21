<!-- Historical responsibility after restructure; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve earlier holders and operating periods.

# Does not own

This file does not own auto-moving unresolved obligations.

# Invariants

Historical assignments survive merger; outstanding responsibilities require exact approved mapping.

# Integration

~~~text
Earlier assignments, proposal and obligation set
   ↓
Historical responsibility after restructure
   ↓
Restructuring review
~~~

# Scalability

Stream stable IDs at frozen cut.

# Determinism

Pin before/after effective intervals.

# Resource safety

Never rewrite original obligation owner.

# Errors

SuccessorUnverified.

# Serialization

Preserve original holder and optional qualified mapping.

# Testing

**Proposed; NotRun.** Proposed merge leaves unresolved holder unchanged.
