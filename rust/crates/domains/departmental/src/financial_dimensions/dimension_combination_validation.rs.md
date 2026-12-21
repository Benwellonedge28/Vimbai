<!-- Current scoped combination validation; planned design only, no implementation claimed. -->

# Ownership

This file owns test authorized department and accounting dimension pairing.

# Does not own

This file does not own reclassifying history or posting current data.

# Invariants

New wrong/unmapped dimension blocks while old posted class preserved.

# Integration

~~~text
Scoped department and date-qualified chart mapping
   ↓
Current scoped combination validation
   ↓
Finance request gate
~~~

# Scalability

Validate bounded dimension groups.

# Determinism

Require Book/scope/date/edition compatibility.

# Resource safety

No fallback from current manager alias.

# Errors

DimensionCombinationMismatch.

# Serialization

Retain safe failure reason and qualified mapping ref.

# Testing

**Proposed; NotRun.** Current unmapped combination refuses without journal change.
