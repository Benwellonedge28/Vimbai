<!-- Cross-record consistency view; planned design only, no implementation claimed. -->

# Ownership

This file owns cross-record consistency view for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Reject wrong-tenant record numerically matching totals.

# Integration

~~~text
Qualified data owner evidence
   ↓
Cross-record consistency view
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed consistency evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in cross-record consistency view.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedConsistencyEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Reject wrong-tenant record numerically matching totals. Confirm no sends or owner effects.
