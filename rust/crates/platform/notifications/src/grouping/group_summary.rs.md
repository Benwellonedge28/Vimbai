<!-- Allowed group summary fields; planned design only, no implementation claimed. -->

# Ownership

This file owns allowed group summary fields at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Private template fields are excluded from summary metadata.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Allowed group summary fields
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped group summary records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying allowed group summary fields.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingGroupSummaryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Private template fields are excluded from summary metadata. Assert no real send or business effect.
