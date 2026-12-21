<!-- Preserve conflict refusal as-is; planned design only, no implementation claimed. -->

# Ownership

This file owns record rejection of stale or incompatible proposed change.

# Does not own

This file does not own rewriting original request or approving alternative.

# Invariants

A-dependent proposal doesn't silently become B-compatible; refusal keeps both bases.

# Integration

~~~text
Scoped requested change and version comparison
   ↓
Preserve conflict refusal as-is
   ↓
Change review history
~~~

# Scalability

Page refused intents by scoped stable ID.

# Determinism

Immutable typed rejection linked to intended original.

# Resource safety

No deletion or unauthorized diagnostic detail.

# Errors

StaleBaseline, RejectionScopeMismatch.

# Serialization

Store old/candidate refs and safe reason.

# Testing

**Proposed; NotRun.** Conflict recorded, no baseline writes.
