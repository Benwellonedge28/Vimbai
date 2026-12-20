<!-- Currency alignment proof; planned design only, no implementation claimed. -->

# Ownership

This file owns currency alignment proof for a named scoped read cut.

# Does not own

This file does not own actual publication, source mutation, transfer, permission issuance or onward disclosure.

# Invariants

Keep USD100/EUR100 separately even in qualified USD220 view.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Currency alignment proof
   ↓
Scoped administrative review, reconciliation or provenance query
~~~

# Scalability

Load indexed currency alignment evidence in bounded pages without collapsing typed missing states.

# Determinism

Bind original source identities and observation cut in currency alignment proof.

# Resource safety

Do not infer independent evidence from matching numeric values or document status.

# Errors

UnqualifiedCurrencyAlignmentEvidence, ScopeMismatch.

# Serialization

Version scope, edition, typed origin and evidence cut independently of display labels.

# Testing

**Proposed; NotRun.** Synthetic: Keep USD100/EUR100 separately even in qualified USD220 view. Confirm no sends or owner effects.
