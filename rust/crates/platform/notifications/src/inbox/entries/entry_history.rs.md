<!-- Immutable entry history and IDs; planned design only, no implementation claimed. -->

# Ownership

This file owns immutable entry history and ids at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Migrate original copy and preserve legacy label only as historical.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Immutable entry history and IDs
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped entry history records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying immutable entry history and ids.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingEntryHistoryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Migrate original copy and preserve legacy label only as historical. Assert no real send or business effect.
