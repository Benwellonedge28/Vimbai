<!-- Scoped source selection evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped source selection evidence for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Matching balances across entities cannot substitute source identity.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Scoped source selection evidence
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed source selection evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in scoped source selection evidence.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedSourceSelectionEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Matching balances across entities cannot substitute source identity. Confirm no sends or owner effects.
