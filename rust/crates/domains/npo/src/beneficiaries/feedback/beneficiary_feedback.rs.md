<!-- Treat feedback as distinct from measured impact; planned design only, no implementation claimed. -->

# Ownership

This file owns Separate observation class.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

Positive feedback cannot substitute verified programme results.

# Integration

~~~text
Scoped reported feedback
   ↓
Treat feedback as distinct from measured impact
   ↓
Authorized administrative and evidence views
~~~

# Scalability

Page scoped entities under fixed owner cuts.

# Determinism

Pin original IDs and rule/effective editions.

# Resource safety

No implicit state changes or disclosure from a read.

# Errors

ScopeDenied, EvidenceIncomplete.

# Serialization

Retain exact source refs and admissible status separately.

# Testing

**Proposed; NotRun.** **NotRun.** With no observations, a programme does not report zero impact or a pass. Approved aggregate publication does not confirm donor delivery or acceptance.
