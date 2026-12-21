<!-- Source registry owner mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns source registry owner mapping for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Distinct IDs persist during catalogue reconciliation.

# Integration

~~~text
Qualified data owner evidence
   ↓
Source registry owner mapping
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed registry evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in source registry owner mapping.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedRegistryEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Distinct IDs persist during catalogue reconciliation. Confirm no sends or owner effects.
