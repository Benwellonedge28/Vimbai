<!-- Expose certificate representation without transferring ownership; planned design only, no implementation claimed. -->

# Ownership

This file owns stateful draft and qualified certificate views keyed by same register position.

# Does not own

This file does not own authority transfer or Book rights.

# Invariants

A certificate references recorded evidence, cannot write title or access

# Integration

~~~text
Scoped ownership register read
   ↓
Expose certificate representation without transferring ownership
   ↓
Certificate consumer
~~~

# Scalability

Generate on demand in bounded output chunks

# Determinism

Fixed template and owner recorded edition

# Resource safety

Do not include unrelated issuer holder data

# Errors

CertificateUnqualified if ownership evidence absent

# Serialization

CertificateId, RegisterPositionId, template edition and status

# Testing

**Proposed; NotRun.** Cross-issuer approval cannot promote certificate or register change.
