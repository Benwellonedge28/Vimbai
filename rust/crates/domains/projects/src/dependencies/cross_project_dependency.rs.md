<!-- Authorize dependency only within qualified visibility; planned design only, no implementation claimed. -->

# Ownership

This file owns link external predecessor proof without disclosing private project.

# Does not own

This file does not own granting cross-project access.

# Invariants

A hidden external predecessor leaves unresolved dependency state; never reports none from lack of visibility.

# Integration

~~~text
Approved local edge and opaque external ref
   ↓
Authorize dependency only within qualified visibility
   ↓
Schedule dependency check
~~~

# Scalability

Scan only qualified scoped refs.

# Determinism

Pin edge origin and predecessor edition.

# Resource safety

Do not leak target existence in errors.

# Errors

ExternalProofUnavailable.

# Serialization

Serialize opaque refs and coverage state.

# Testing

**Proposed; NotRun.** Hide predecessor and don't publish cleared schedule.
