<!-- Ledger source identity reference; planned design only, no implementation claimed. -->

# Ownership

This file owns ledger source identity reference for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Reject cross-entity swapped journal IDs despite equal values.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Ledger source identity reference
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed ledger snapshot binding evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in ledger source identity reference.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedLedgerSnapshotBindingEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Reject cross-entity swapped journal IDs despite equal values. Confirm no sends or owner effects.
