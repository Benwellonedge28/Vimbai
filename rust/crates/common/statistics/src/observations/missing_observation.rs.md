<!-- Explicit missing observation; planned design only, no implementation claimed. -->

# Ownership

This file owns one observation's missing-specific identity and qualification state.

# Does not own

This file does not own imputing a default or redefining sample membership.

# Invariants

Keep one stable record for a missing observation and its reason. Numeric zero is a measured value, not a substitute.

# Integration

~~~text
Typed source record and scope
   ↓
Explicit missing observation
   ↓
Sample qualification
~~~

# Scalability

Page by scoped observation ID.

# Determinism

Preserve source revision and absence classification.

# Resource safety

Do not include protected raw samples in errors.

# Errors

Missing, ObservedZero and UnavailableScope differ.

# Serialization

Store stable ID, unit and typed presence.

# Testing

**Proposed; NotRun.** [1, Missing, 3, 5] with explicit exclusion keeps three eligible observations and one missing.
