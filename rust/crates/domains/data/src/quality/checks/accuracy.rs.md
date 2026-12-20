<!-- Accuracy witness; planned design only, no implementation claimed. -->

# Ownership

This file owns accuracy witness for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

An exact aggregate can still be inaccurate for a selected tenant.

# Integration

~~~text
Qualified data owner evidence
   ↓
Accuracy witness
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed accuracy evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in accuracy witness.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedAccuracyEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: An exact aggregate can still be inaccurate for a selected tenant. Confirm no sends or owner effects.
