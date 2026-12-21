<!-- Historical snapshot stable lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns historical snapshot stable lookup for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Keep issued R1 exact reference even after R2 content changes.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Historical snapshot stable lookup
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed snapshot reference evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in historical snapshot stable lookup.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedSnapshotReferenceEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Keep issued R1 exact reference even after R2 content changes. Confirm no sends or owner effects.
