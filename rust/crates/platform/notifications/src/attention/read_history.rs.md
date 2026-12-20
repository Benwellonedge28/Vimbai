<!-- Recipient read history; planned design only, no implementation claimed. -->

# Ownership

This file owns recipient read history at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Reading one copy never updates the other recipient copy.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Recipient read history
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped read history records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying recipient read history.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingReadHistoryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Reading one copy never updates the other recipient copy. Assert no real send or business effect.
