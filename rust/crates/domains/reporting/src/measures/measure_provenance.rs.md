<!-- Measure currency provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns measure currency provenance at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

USD and EUR source values stay separate beside qualified USD220 result.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Measure currency provenance
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped measure provenance entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing measure currency provenance.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteMeasureProvenanceEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: USD and EUR source values stay separate beside qualified USD220 result. Confirm no external send or owner mutation.
