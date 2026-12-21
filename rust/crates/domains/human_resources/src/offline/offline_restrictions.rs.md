<!-- Revoked authority stops offline replay; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluate current eligibility of original queued HR request.

# Does not own

This file does not own deleting permitted local history or forcing approval.

# Invariants

Queued action under revoked assignment remains provisional; prior accepted operation may still be resolved if authorized.

# Integration

~~~text
Original request ID, device epoch and live grant
   ↓
Revoked authority stops offline replay
   ↓
HR original intent admission
~~~

# Scalability

Limit bounded pending operations by policy.

# Determinism

Separate current authorization from semantic digest.

# Resource safety

Never create a fresh ID or undisclosed effects after revocation.

# Errors

RevokedAuthority and OutcomeUnknown.

# Serialization

Keep original queue state and qualified owner receipt distinct.

# Testing

**Proposed; NotRun.** Revoked correction cannot advance observed employment/time.
