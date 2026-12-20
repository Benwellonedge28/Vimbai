<!-- Edition-bound approval reference; planned design only, no implementation claimed. -->

# Ownership

This file owns identity of an immutable budget revision.

# Does not own

This file does not own accounting reports or actor authority.

# Invariants

Approval and every material change bind the exact edition. Earlier approval is not inherited by a changed edition.

# Integration

~~~text
Budget editor and approval owner
   ↓
Edition-bound approval reference
   ↓
Edition admission and readers
~~~

# Scalability

Traverse only scoped ancestry with a bound.

# Determinism

Pin edition and ordered parent link.

# Resource safety

Reject unknown or cross-Book parent revisions.

# Errors

EditionUnapproved, WrongScope.

# Serialization

Serialize parent, scope and edition IDs independently.

# Testing

**Proposed; NotRun.** R1 approved and R2 changed: R1 cannot admit R2; accounting statement unchanged.
