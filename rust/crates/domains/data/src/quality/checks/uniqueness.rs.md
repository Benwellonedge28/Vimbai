<!-- Scoped identity uniqueness; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped identity uniqueness for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Same label remains valid for two distinct source IDs.

# Integration

~~~text
Qualified data owner evidence
   ↓
Scoped identity uniqueness
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed uniqueness evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in scoped identity uniqueness.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedUniquenessEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Same label remains valid for two distinct source IDs. Confirm no sends or owner effects.
