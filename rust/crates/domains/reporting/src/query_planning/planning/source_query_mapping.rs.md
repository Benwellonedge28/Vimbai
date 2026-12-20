<!-- Report query provenance mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns report query provenance mapping for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Keep source entity identity attached to exact journal selection.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Report query provenance mapping
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed source query mapping evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in report query provenance mapping.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedSourceQueryMappingEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Keep source entity identity attached to exact journal selection. Confirm no sends or owner effects.
