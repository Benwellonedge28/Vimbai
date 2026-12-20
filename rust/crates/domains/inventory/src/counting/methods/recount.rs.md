<!-- Cut-bound recount; planned design only, no implementation claimed. -->

# Ownership

This file owns retain confirmed count observation and cut.

# Does not own

This file does not own live quantity adjustment approval.

# Invariants

Count 8 against 10 remains -2 after subsequent +3; approved delta later applies 13 to 11, not 8.

# Integration

~~~text
Expected C1 and independent recount
   ↓
Cut-bound recount
   ↓
Variance approval owner
~~~

# Scalability

Page count scope without instrument limits.

# Determinism

Bind effective-time membership and frozen expected version.

# Resource safety

Do not expose blind expected amounts to operator.

# Errors

ConflictingRecount and IncompleteCoverage differ.

# Serialization

Keep attempt IDs, cut and exact observed units.

# Testing

**Proposed; NotRun.** Verify original -2 remains and no adjustment before owner approval.
