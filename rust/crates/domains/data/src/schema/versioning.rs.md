<!-- Immutable schema edition view; planned design only, no implementation claimed. -->

# Ownership

This file owns immutable schema edition view for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Later migration error does not alter last approved edition.

# Integration

~~~text
Qualified data owner evidence
   ↓
Immutable schema edition view
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed versioning evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in immutable schema edition view.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedVersioningEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Later migration error does not alter last approved edition. Confirm no sends or owner effects.
