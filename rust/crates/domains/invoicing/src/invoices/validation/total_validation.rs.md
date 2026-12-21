<!-- Conserve exact gross and stated deductions; planned design only, no implementation claimed. -->

# Ownership

This file owns 95 pre-tax and known final only where proof.

# Does not own

This file does not own Payment execution, cash movement, automatic external dispatch or authoritative journal effects.

# Invariants

Tax/money vectors cannot silently fill unknowns.

# Integration

~~~text
Frozen price100, qualified discount5 and independent tax shares
   ↓
Conserve exact gross and stated deductions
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

**Proposed; NotRun.** A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice.
