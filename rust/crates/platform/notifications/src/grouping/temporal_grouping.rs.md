<!-- Window-based notification grouping; planned design only, no implementation claimed. -->

# Ownership

This file owns window-based notification grouping at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Quiet-hours deferral remains distinct from delivered state.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Window-based notification grouping
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped temporal grouping records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying window-based notification grouping.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingTemporalGroupingEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Quiet-hours deferral remains distinct from delivered state. Assert no real send or business effect.
