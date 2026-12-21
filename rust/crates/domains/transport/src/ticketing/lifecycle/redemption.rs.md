<!-- Provisional scan versus one-use redemption; planned design only, no implementation claimed. -->

# Ownership

This file owns guarded consumption of scoped entitlement.

# Does not own

This file does not own boarding proof, issuing fare authority or funds movement.

# Invariants

Offline scan remains provisional. Qualify single-use consumption only with current issued entitlement and authority, expected revision and exact journey leg. Preserve rejected contender history without decrement. Redemption is not boarding proof.

# Integration

~~~text
Issued entitlement and authorized journey admission
   ↓
Provisional scan versus one-use redemption
   ↓
Ticket and boarding readers
~~~

# Scalability

Resume each queued item with explicit conflict result.

# Determinism

Pin source identity, journey and expected revision.

# Resource safety

Recheck revocation and resolve original receipt after lost reply.

# Errors

EntitlementRevoked, CompetingRedemption, ReplayConflict.

# Serialization

Entitlement/leg/version, provisional observation and result receipt.

# Testing

**Proposed; NotRun.** Two scans reconnect. One eligible redemption commits; the other conflicts, and its transport has no boarding effect.
