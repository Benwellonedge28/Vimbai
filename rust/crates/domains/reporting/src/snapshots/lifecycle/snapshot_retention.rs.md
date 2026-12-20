<!-- Original edition retention view; planned design only, no implementation claimed. -->

# Ownership

This file owns original edition retention view for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Authorized R1 access remains while R2 gets its own decision.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Original edition retention view
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed snapshot retention evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in original edition retention view.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedSnapshotRetentionEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Authorized R1 access remains while R2 gets its own decision. Confirm no sends or owner effects.
