<!-- Template-pinned request conversion; planned design only, no implementation claimed. -->

# Ownership

This file owns one draft lineage from source request and template edition.

# Does not own

This file does not own activation or replacing earlier drafts.

# Invariants

Conversion retry returns original draft, retaining template v1 across v2 publication; missing field blocks submission only

# Integration

~~~text
Qualified request plus template reference
   ↓
Template-pinned request conversion
   ↓
Contract drafting
~~~

# Scalability

indexed original conversion key

# Determinism

pin request revision and template edition

# Resource safety

no new draft after unknown completion without resolution

# Errors

ReplayConflict, SubmissionIncomplete

# Serialization

request ref plus exact template revision and draft ID

# Testing

**Proposed; NotRun.** Convert twice under original ID; one v1 draft retained with missing-field submission refusal.
