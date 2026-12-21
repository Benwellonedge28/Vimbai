<!-- Scoped report snapshot identity; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped report snapshot identity for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Equal-value rows under two entities are different evidence.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Scoped report snapshot identity
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed snapshot identity evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in scoped report snapshot identity.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedSnapshotIdentityEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Equal-value rows under two entities are different evidence. Confirm no sends or owner effects.
