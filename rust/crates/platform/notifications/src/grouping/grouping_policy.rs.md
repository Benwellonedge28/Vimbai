<!-- Time-policy grouping metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns time-policy grouping metadata at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Daylight transition does not fabricate extra occurrence.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Time-policy grouping metadata
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped grouping policy records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying time-policy grouping metadata.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingGroupingPolicyEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Daylight transition does not fabricate extra occurrence. Assert no real send or business effect.
