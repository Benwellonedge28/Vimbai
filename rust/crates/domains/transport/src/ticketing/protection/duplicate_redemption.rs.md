<!-- Single-use fare record protection; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify one admitted redemption record with current authority.

# Does not own

This file does not own collecting money or issuing tickets.

# Invariants

Two provisional device records cannot both consume one authorized use; revoked ticket qualifies neither.

# Integration

~~~text
Issued ticket revision and recorded device claims
   ↓
Single-use fare record protection
   ↓
Redemption owner
~~~

# Scalability

Serialize candidate claims per use.

# Determinism

Freeze scope and applicable revocation cut.

# Resource safety

Provisional cached state gives no durable grant.

# Errors

RedemptionConflict and RevokedIssuance.

# Serialization

Retain winning original receipt and separate rejected attempt.

# Testing

**Proposed; NotRun.** Race two; one or zero based on applicable revocation.
