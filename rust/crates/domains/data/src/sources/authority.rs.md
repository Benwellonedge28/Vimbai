<!-- Source read authority evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns source read authority evidence for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Revoked recipient gets no generated metadata.

# Integration

~~~text
Qualified data owner evidence
   ↓
Source read authority evidence
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed authority evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in source read authority evidence.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedAuthorityEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Revoked recipient gets no generated metadata. Confirm no sends or owner effects.
