<!-- Scoped schema lookup view; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped schema lookup view for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Same display name independently resolves two approved IDs by scope.

# Integration

~~~text
Qualified data owner evidence
   ↓
Scoped schema lookup view
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed registry evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in scoped schema lookup view.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedRegistryEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Same display name independently resolves two approved IDs by scope. Confirm no sends or owner effects.
