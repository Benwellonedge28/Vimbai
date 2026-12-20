<!-- Keep unknown distinct from rejected; planned design only, no implementation claimed. -->

# Ownership

This file owns Pending original effect status.

# Does not own

This file does not own Issuing replacement attempt.

# Invariants

Resolve original identity before repeating any accepted application.

# Integration

~~~text
Interrupted owner request
   ↓
Keep unknown distinct from rejected
   ↓
AR recovery
~~~

# Scalability

Bound resumed lookups.

# Determinism

Pin original semantic digest.

# Resource safety

No fresh request.

# Errors

OutcomeUnknown.

# Serialization

Original operation and current status.

# Testing

**Proposed; NotRun.** Unresolved USD30 application never decremented twice.
