<!-- Inert event envelope admission; planned design only, no implementation claimed. -->

# Ownership

This file owns validate typed scoped event before record.

# Does not own

This file does not own broadcasting or applying business logic.

# Invariants

Same identity and digest represent one admitted record; unsupported reassignment conflicts.

# Integration

~~~text
Proposed envelope and schema registry
   ↓
Inert event envelope admission
   ↓
Event storage admission
~~~

# Scalability

Validate bounded payload metadata.

# Determinism

Match stable scoped identity/version.

# Resource safety

No broadcast on invalid envelope.

# Errors

EnvelopeInvalid, IntentConflict.

# Serialization

Store exact schema/ref and canonical digest.

# Testing

**Proposed; NotRun.** Change payload under same ID; original alone remains.
