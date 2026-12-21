<!-- Explicit provisional result; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve original outcome and preserve pending draft.

# Does not own

This file does not own retrying downstream on unknown.

# Invariants

Revision7 queued after owner advances8 stays provisional; same durable original resolves once.

# Integration

~~~text
Original operation and current owner revision
   ↓
Explicit provisional result
   ↓
Offline recovery view
~~~

# Scalability

Index outstanding intents by scope.

# Determinism

Digest and revision must match qualified proof.

# Resource safety

Do not license downstream effects from unknown.

# Errors

RevisionConflict, OutcomeUnknown.

# Serialization

Persist draft and accepted original separately.

# Testing

**Proposed; NotRun.** Reject rev7 admission; recover distinct lost reply without duplicate.
