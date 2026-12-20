<!-- Prevent stale Payroll replay; planned design only, no implementation claimed. -->

# Ownership

This file owns guard scoped mutation at expected version and same semantic identity.

# Does not own

This file does not own sending money or generating competing effects.

# Invariants

Lost reply resolves original receipt; concurrent version change invalidates stale retries, revocation prevents admin effect.

# Integration

~~~text
Scoped original action, current grant and expected revision
   ↓
Prevent stale Payroll replay
   ↓
Payroll owner admission
~~~

# Scalability

Serialize only same protected run key.

# Determinism

Check scope and digest atomically against version.

# Resource safety

Don't re-submit with new ID if unresolved.

# Errors

StaleRevision, OutcomeUnknown.

# Serialization

Persist accepted revision with prior exact request ID.

# Testing

**Proposed; NotRun.** Crash/retry preserves one accepted correction only.
