<!-- Sealed reader scope evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns sealed reader scope evidence for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Revoked reader cannot use older snapshot to disclose row count.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Sealed reader scope evidence
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed snapshot scope evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in sealed reader scope evidence.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedSnapshotScopeEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Revoked reader cannot use older snapshot to disclose row count. Confirm no sends or owner effects.
