<!-- Typed qualified revision comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns comparing fields under compatible version and presence semantics.

# Does not own

This file does not own approval or migrating records.

# Invariants

Omission, explicit null and exact zero are distinct; facts outside authorized scope are withheld.

# Integration

~~~text
Scoped immutable snapshots
   ↓
Typed qualified revision comparison
   ↓
Authorized comparison
~~~

# Scalability

Page deltas without claiming completion early.

# Determinism

Compare by stable field IDs and schema edition.

# Resource safety

Do not echo hidden values in traces.

# Errors

IncompatibleSchema differs from Withheld.

# Serialization

Store both revisions and typed old/new presence.

# Testing

**Proposed; NotRun.** A missing amount at R1 and explicit zero at R2 yield a real delta.
