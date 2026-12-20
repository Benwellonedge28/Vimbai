<!-- Producer lineage query; planned design only, no implementation claimed. -->

# Ownership

This file owns producer lineage query at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Candidate event cannot impersonate independent Ledger receipt.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Producer lineage query
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped producer query records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying producer lineage query.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingProducerQueryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Candidate event cannot impersonate independent Ledger receipt. Assert no real send or business effect.
