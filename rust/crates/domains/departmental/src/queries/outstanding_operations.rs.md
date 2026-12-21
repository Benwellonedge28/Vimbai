<!-- Outstanding includes unknown owner result; planned design only, no implementation claimed. -->

# Ownership

This file owns read unresolved original scoped operation states.

# Does not own

This file does not own retrying or deciding rejection.

# Invariants

Missing downstream receipt after dispatch remains OutcomeUnknown; lost local reply resolves original effect once.

# Integration

~~~text
Local outcome/owner receipt status and current grant
   ↓
Outstanding includes unknown owner result
   ↓
Recovery dashboard
~~~

# Scalability

Index original pending IDs and bounded cursor.

# Determinism

Freeze viewed cut, recheck authorization live.

# Resource safety

Unknown not failure and no duplicate effects.

# Errors

OwnerOutcomeUnknown.

# Serialization

Serialize pending and confirmed roles separately.

# Testing

**Proposed; NotRun.** Restart after known local effect with absent downstream receipt and show unknown.
