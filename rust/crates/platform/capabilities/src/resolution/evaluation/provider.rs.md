<!-- Installed provider qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns selecting an eligible registered provider for a capability.

# Does not own

This file does not own provider registration or operation execution.

# Invariants

An existing descriptor alone does not qualify a provider; require compatible owner registration and observed readiness.

# Integration

~~~text
Pinned descriptor and provider evidence
   ↓
Installed provider qualification
   ↓
Capability resolver
~~~

# Scalability

Index scoped candidates without semantic caps.

# Determinism

Resolve against one snapshot and explicit precedence.

# Resource safety

Exclude unapproved or out-of-scope providers before listing.

# Errors

NoProvider, IncompatibleProvider and ReadinessUnknown are distinct.

# Serialization

Record selected provider ref or typed unavailability with evidence revision.

# Testing

**Proposed; NotRun.** With no approved registration show unavailable, never executable.
