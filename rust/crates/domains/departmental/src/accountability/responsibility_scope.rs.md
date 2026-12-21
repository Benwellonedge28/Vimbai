<!-- Action-specific delegated scope; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify eligible action range without implying unrelated authority.

# Does not own

This file does not own granting roles or issuing exceptions.

# Invariants

Temporary approval only covers named amount/action/period; revoked or expired can't apply.

# Integration

~~~text
Versioned delegation and current decision scope
   ↓
Action-specific delegated scope
   ↓
Department admission
~~~

# Scalability

Index by actor, intent and effective bound.

# Determinism

Use exact amount and expiry comparison.

# Resource safety

Do not expose other Book grants.

# Errors

DelegationExpired, ActionOutOfScope.

# Serialization

Record private authority ref and safe reason.

# Testing

**Proposed; NotRun.** Revoke before write and preserve mismatch refusal.
