<!-- Visible grouping counts; planned design only, no implementation claimed. -->

# Ownership

This file owns visible grouping counts at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

A foreign copy cannot contribute counts to caller's unread state.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Visible grouping counts
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped group statistics records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying visible grouping counts.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingGroupStatisticsEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: A foreign copy cannot contribute counts to caller's unread state. Assert no real send or business effect.
