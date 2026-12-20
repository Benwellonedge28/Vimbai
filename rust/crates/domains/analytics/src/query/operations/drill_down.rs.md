<!-- Authorized aggregate detail lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns authorized aggregate detail lookup for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Revoked reader cannot see existence or counts on cached detail.

# Integration

~~~text
Qualified analytics owner evidence
   ↓
Authorized aggregate detail lookup
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed drill down evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in authorized aggregate detail lookup.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedDrillDownEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Revoked reader cannot see existence or counts on cached detail. Confirm no sends or owner effects.
