<!-- Replay at exact owner authority; planned design only, no implementation claimed. -->

# Ownership

This file owns check run stage transitions for original stable intent and current permission.

# Does not own

This file does not own running payouts or post automatically.

# Invariants

After lost reply original operation resolves once; stale queued submission with revoked source role cannot apply.

# Integration

~~~text
Original mutation/scope, current authority and owner result
   ↓
Replay at exact owner authority
   ↓
Payroll transition guard
~~~

# Scalability

Serialize per exact run/version.

# Determinism

Pin original digest live authority separately.

# Resource safety

Unknown cannot create replacement intent.

# Errors

AuthorityRevoked, OutcomeUnknown.

# Serialization

Store prior/next stage and independent receipt result.

# Testing

**Proposed; NotRun.** Revoke offline actor and ensure no stage mutation.
