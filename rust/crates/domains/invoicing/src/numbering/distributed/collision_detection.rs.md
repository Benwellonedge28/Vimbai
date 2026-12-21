<!-- Identify exact numbering conflicts; planned design only, no implementation claimed. -->

# Ownership

This file owns Collision vs safe original replay.

# Does not own

This file does not own Payment execution, cash movement, automatic external dispatch or authoritative journal effects.

# Invariants

No duplicate number/effects by alias.

# Integration

~~~text
Issuer scoped number and frozen source edition
   ↓
Identify exact numbering conflicts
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

**Proposed; NotRun.** A quote for USD 100 is only a quote. Approved issuance creates one numbered invoice identified and frozen by scope; retry yields original issued result, not a second number.
