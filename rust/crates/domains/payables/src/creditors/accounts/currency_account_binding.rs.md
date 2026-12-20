<!-- Require native denomination scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified native account view or mismatch.

# Does not own

This file does not own Payment execution, cash movement, automatic external dispatch or authoritative journal effects.

# Invariants

Equal numerical totals in different currencies do not reconcile.

# Integration

~~~text
Exact creditor, account and currency mapping
   ↓
Require native denomination scope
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

**Proposed; NotRun.** Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked.
