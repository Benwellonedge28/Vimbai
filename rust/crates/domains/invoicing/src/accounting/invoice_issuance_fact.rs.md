<!-- Capture actual numbered edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Independent issued evidence.

# Does not own

This file does not own Issuing or consuming number.

# Invariants

Draft quote cannot produce issuance fact; require owning issued document proof.

# Integration

~~~text
Issued registry
   ↓
Capture actual numbered edition
   ↓
Accounting intake
~~~

# Scalability

Page editions.

# Determinism

Bind edition and issuer.

# Resource safety

No draft promotion.

# Errors

IssuanceUnverified.

# Serialization

Original numbered edition.

# Testing

**Proposed; NotRun.** Quote USD100 no fact until issue; retry same edition.
