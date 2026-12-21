<!-- Digest grouping proof; planned design only, no implementation claimed. -->

# Ownership

This file owns digest grouping proof at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Exclude revoked report when examining original pending occurrence.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Digest grouping proof
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped digest grouping records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying digest grouping proof.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingDigestGroupingEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Exclude revoked report when examining original pending occurrence. Assert no real send or business effect.
