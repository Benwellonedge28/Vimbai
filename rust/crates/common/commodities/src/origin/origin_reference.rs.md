<!-- Origin assertion reference; planned design only, no implementation claimed. -->

# Ownership

This file owns keeping declared, independently verified and unavailable origin claims separate per lot.

# Does not own

This file does not own issuing certificates or determining legal status.

# Invariants

Supplier statement can qualify declared origin only. Independent scoped evidence is necessary to qualify verified origin.

# Integration

~~~text
Supplier assertion and approved source proof
   ↓
Origin assertion reference
   ↓
Origin projection
~~~

# Scalability

Page scoped origin assertions by lot.

# Determinism

Freeze statement and confirmation revisions independently.

# Resource safety

Do not disclose protected provenance outside authorized audience.

# Errors

ClaimOnly, EvidenceMismatch and Verified differ.

# Serialization

Store named origin, scope and separate source and qualification refs.

# Testing

**Proposed; NotRun.** Country supplied by seller without independent proof displays claimed, not certified.
