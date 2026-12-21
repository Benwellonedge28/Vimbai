<!-- Replay-safe allocation identity; planned design only, no implementation claimed. -->

# Ownership

This file owns stable allocation and distributed-result identity.

# Does not own

This file does not own selecting basis or writing journals.

# Invariants

Same ID binds input digest and original result; changed input conflicts and UndefinedBasis consumes nothing

# Integration

~~~text
Approved allocation request
   ↓
Replay-safe allocation identity
   ↓
Allocation history
~~~

# Scalability

indexed scoped lookup before work

# Determinism

pin basis, rounding and recipient IDs in digest

# Resource safety

do not double apply after lost reply

# Errors

ReplayConflict, UndefinedBasis

# Serialization

allocation ID and exact residual result reference

# Testing

**Proposed; NotRun.** 100.01/3 allocates 33.34,33.34,33.33 once; zero driver leaves 100.01 unassigned.
