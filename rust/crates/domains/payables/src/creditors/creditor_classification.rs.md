<!-- Separate supplier roles explicitly; planned design only, no implementation claimed. -->

# Ownership

This file owns Versioned role classification.

# Does not own

This file does not own Payment execution, cash movement, automatic external dispatch or authoritative journal effects.

# Invariants

Same name in different creditor roles stays separate.

# Integration

~~~text
Scoped relationship and approved category evidence
   ↓
Separate supplier roles explicitly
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

**Proposed; NotRun.** A USD 100 accepted supplier bill is one open item. A repeat invoice import does not double it; a same-number bill from another qualified creditor remains distinct.
