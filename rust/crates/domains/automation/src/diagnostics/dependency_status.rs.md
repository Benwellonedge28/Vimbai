<!-- Unavailable qualification dependency; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish missing Runtime/owner proof in design verification.

# Does not own

This file does not own pretending test deployment or completion.

# Invariants

Inert timeout-after-commit fixture without required provider changes status to Blocked.

# Integration

~~~text
Fixture identity and required owner coverage
   ↓
Unavailable qualification dependency
   ↓
Readiness report
~~~

# Scalability

Aggregate by dependency and evidence identity.

# Determinism

Pin exact build and tested profile.

# Resource safety

Never use partial execution as pass.

# Errors

BlockedDependency, NotRun.

# Serialization

Keep reason, expected witness and status.

# Testing

**Proposed; NotRun.** Omit Runtime proof and confirm Blocked.
