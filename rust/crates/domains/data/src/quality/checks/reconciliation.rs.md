<!-- Record reconciliation check; planned design only, no implementation claimed. -->

# Ownership

This file owns record reconciliation check for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Reconcile source identities not just total values.

# Integration

~~~text
Qualified data owner evidence
   ↓
Record reconciliation check
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed reconciliation evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in record reconciliation check.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedReconciliationEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Reconcile source identities not just total values. Confirm no sends or owner effects.
