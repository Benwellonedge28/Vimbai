<!-- Qualify individual line values and units; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped valid line/variance status.

# Does not own

This file does not own Payment execution, cash movement, automatic external dispatch or authoritative journal effects.

# Invariants

Ten observed and seven accepted no qualified USD20.

# Integration

~~~text
Exact supplier claims plus matched source evidence
   ↓
Qualify individual line values and units
   ↓
Authorized administrative and historical evidence consumers
~~~

# Scalability

Page scoped facts under one fixed cut and preserve omissions.

# Determinism

Pin original scope, exact native Money, effective rules and source versions.

# Resource safety

Protect retained identities and originals from stale or unqualified evidence.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry owner-qualified references and independent observation, approval and durable effect statuses.

# Testing

**Proposed; NotRun.** Ten units are ordered at USD 2, but only seven accepted; USD 14 supported and USD 6 disputed. Never pass the full USD 20 on dispatch evidence alone.
