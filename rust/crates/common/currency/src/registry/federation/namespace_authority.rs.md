<!-- Federated namespace authority; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying registry provenance within its admitted namespace.

# Does not own

This file does not own recognizing legal tender or performing transactions.

# Invariants

A registry authorized for one namespace may not issue equivalent definitions for another simply because codes look alike.

# Integration

~~~text
Registration and trusted authority reference
   ↓
Federated namespace authority
   ↓
Federation resolver
~~~

# Scalability

Resolve exact namespace/edition in bounded reads.

# Determinism

Pin scope and effective publication revision.

# Resource safety

Do not surface private authority details to unrelated readers.

# Errors

AuthorityMissing and NamespaceMismatch differ.

# Serialization

Record scoped registry owner and compatible edition refs.

# Testing

**Proposed; NotRun.** Local token entry cannot certify itself as fiat or inherit official tender.
