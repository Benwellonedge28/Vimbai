<!-- Require current authorization; planned design only, no implementation claimed. -->

# Ownership

This file owns Reevaluate work and inspection transition proofs after reconnect.

# Does not own

This file does not own Issuing grants or releasing equipment.

# Invariants

Offline approval cache cannot qualify owner effect

# Integration

~~~text
Workflow and Access Control evidence
   ↓
Require current authorization
   ↓
Maintenance write admission
~~~

# Scalability

Use scoped current evidence lookups

# Determinism

Pin exact intended transition and proof revision

# Resource safety

Keep draft even on refusal when permitted

# Errors

Denied and missing evidence separate

# Serialization

Operation ID, intent revision and proof cut

# Testing

**Proposed; NotRun.** Offline pending draft reconnects without permit and remains pending
