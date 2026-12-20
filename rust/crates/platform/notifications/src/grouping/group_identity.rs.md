<!-- Group identity boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns group identity boundary at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Matching subject across recipients does not merge owner copies.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Group identity boundary
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped group identity records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying group identity boundary.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingGroupIdentityEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Matching subject across recipients does not merge owner copies. Assert no real send or business effect.
