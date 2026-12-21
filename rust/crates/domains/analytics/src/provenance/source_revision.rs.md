<!-- Scoped stream revision evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped stream revision evidence for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Keep old issued snapshot immutable when newly completing event gap.

# Integration

~~~text
Qualified analytics owner evidence
   ↓
Scoped stream revision evidence
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed source revision evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in scoped stream revision evidence.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedSourceRevisionEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Keep old issued snapshot immutable when newly completing event gap. Confirm no sends or owner effects.
